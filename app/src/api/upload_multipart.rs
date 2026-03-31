use actix_multipart::Multipart;
use actix_web::{Error, HttpRequest, HttpResponse, cookie::Cookie, web};
use base62;
use cookie::CookieJar;
use futures_util::stream::StreamExt;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::error::S3Error;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serde::Serialize;
use serde_json::json;
use std::env;
use uuid::Uuid;

use crate::AppState;
use crate::entities::files;
use crate::entities::users;
use crate::entities::stat_events;
use crate::entities::aggregate_stats;

// Constants for StatEvent types
const EVENT_TYPE_DIRECTORY: &str = "DIRECTORY";
const EVENT_TYPE_FILE: &str = "FILE";
const EVENT_TYPE_STORAGE: &str = "STORAGE";

#[derive(Serialize)]
struct FileDetail {
    name: String,
    size: u64,
}

async fn get_s3_bucket() -> Result<Box<Bucket>, S3Error> {
    let access_key = env::var("S3_ACCESS_KEY");
    let secret_key = env::var("S3_SECRET_KEY");

    let credentials = if let (Ok(access), Ok(secret)) = (access_key, secret_key) {
        Credentials::new(Some(&access), Some(&secret), None, None, None).unwrap()
    } else {
        println!(
            "WARNING: S3 credentials not found in environment variables. Using hardcoded credentials for local development."
        );
        Credentials::new(
            Some("K08QNF0VZWDQJ2TSFUXW"),
            Some("67zcfTLfen9BJ3xT5BI9Eveh0U4HJ2A0mKdDxzdb"),
            None,
            None,
            None,
        )
        .unwrap()
    };

    let bucket_name = env::var("S3_BUCKET").unwrap();
    let region = env::var("S3_REGION").unwrap().parse().unwrap();

    let bucket = Bucket::new(&bucket_name, region, credentials)?;
    Ok(bucket)
}

async fn check_and_update_storage(
    user_id: i32,
    file_size: u64,
    app_state: &web::Data<AppState>,
    max_user_storage_bytes: i64,
) -> Result<(), Error> {
    let conn = &app_state.conn;

    let user = users::Entity::find_by_id(user_id)
        .one(conn)
        .await
        .map_err(|e| {
            eprintln!("Database error fetching user for storage check: {}", e);
            actix_web::error::ErrorInternalServerError("Database error")
        })?
        .ok_or_else(|| {
            eprintln!("User with ID {} not found for storage check.", user_id);
            actix_web::error::ErrorUnauthorized("User not found")
        })?;

    let new_storage_used = user.storage_used + file_size as i64;

    if new_storage_used > max_user_storage_bytes {
        eprintln!(
            "User {} storage limit exceeded: current {} + new {} > max {}",
            user_id, user.storage_used, file_size, max_user_storage_bytes
        );
        return Err(actix_web::error::ErrorBadRequest(
            "Storage limit exceeded. Please delete some files or upgrade your plan.",
        ));
    }

    let mut user_active_model: users::ActiveModel = user.into();
    user_active_model.storage_used = Set(new_storage_used);
    user_active_model.update(conn).await.map_err(|e| {
        eprintln!("Database error updating user storage: {}", e);
        actix_web::error::ErrorInternalServerError("Failed to update user storage")
    })?;

    Ok(())
}

async fn get_user_id_from_request(
    req: &HttpRequest,
    app_state: &web::Data<AppState>,
) -> Result<i32, Error> {
    let mut jar = CookieJar::new();
    let cookies = req.cookies().map_err(|e| {
        eprintln!("Error getting cookies: {}", e);
        actix_web::error::ErrorInternalServerError("Failed to get cookies")
    })?;

    for cookie in cookies.iter() {
        jar.add_original(cookie.clone());
    }

    let private_jar = jar.private(&app_state.secret_key);

    let user_id_str = private_jar
        .get("fit-session")
        .map(|c: Cookie| c.value().to_owned())
        .ok_or_else(|| {
            eprintln!("'fit-session' cookie not found.");
            actix_web::error::ErrorUnauthorized("Session cookie not found")
        })?;

    let user_id = user_id_str.parse::<i32>().map_err(|e| {
        eprintln!("Error parsing user ID from cookie: {}", e);
        actix_web::error::ErrorBadRequest("Invalid user ID in session cookie")
    })?;

    // Verify if the user exists in the database
    let user_exists = users::Entity::find_by_id(user_id)
        .one(&app_state.conn)
        .await
        .map_err(|e| {
            eprintln!("Database error checking user existence: {}", e);
            actix_web::error::ErrorInternalServerError("Database error")
        })?
        .is_some();

    if !user_exists {
        eprintln!("User with ID {} not found in database.", user_id);
        return Err(actix_web::error::ErrorUnauthorized("User not found"));
    }

    Ok(user_id)
}

pub async fn upload(
    req: HttpRequest,
    mut payload: Multipart,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    // get user cookie
    // decode user id
    let user_id = get_user_id_from_request(&req, &data).await?;

    const MIN_CHUNK_SIZE: usize = 5 * 1024 * 1024; // 5MB for S3 multipart
    const MAX_FILES: usize = 1000;
    const MAX_UPLOAD_SIZE_BYTES: u64 = 10 * 1024 * 1024 * 1024; // 10 GB
    const MAX_USER_STORAGE_BYTES: i64 = 10 * 1024 * 1024 * 1024; // 10 GB

    let conn = &data.conn;
    let dir_uuid = Uuid::new_v4();
    let file_model = files::ActiveModel {
        dir_uuid4: Set(dir_uuid),
        user_id: Set(user_id),
        is_private: Set(true),
        files_count: Set(0),  // Initialize with 0, will be updated later
        total_size: Set(0),   // Initialize with 0, will be updated later
        ..Default::default()
    };
    let inserted_file_model = file_model.insert(conn).await.map_err(|e| {
        eprintln!("Error inserting file model: {}", e);
        actix_web::error::ErrorInternalServerError("Failed to insert file record")
    })?;
    let file_id = inserted_file_model.id;
    let url_base62 = base62::encode(file_id as u128);

    let mut file_model_for_url_update: files::ActiveModel = inserted_file_model.into();
    file_model_for_url_update.url_base62 = Set(Some(url_base62.clone()));
    let file_model_with_url = file_model_for_url_update.update(conn).await.map_err(|e| {
        eprintln!("Error updating file model with URL: {}", e);
        actix_web::error::ErrorInternalServerError("Failed to update file record with URL")
    })?;

    let mut file_details = Vec::new();
    let mut file_count = 0;
    let mut total_upload_size: u64 = 0; // Initialize total_upload_size

    while let Some(item) = payload.next().await {
        file_count += 1;
        if file_count > MAX_FILES {
            return Ok(HttpResponse::BadRequest().json(json!({
                "error": format!("File limit exceeded. A maximum of {} files is allowed.", MAX_FILES)
            })));
        }

        if let Err(e) = item {
            eprintln!("Multipart field error: {}", e);
            continue;
        }

        let mut field = item.unwrap();
        let content_disposition = field.content_disposition();
        let filename = content_disposition
            .expect("filename error")
            .get_filename()
            .map_or_else(|| "unknown".to_string(), |f| f.to_string());

        let s3_path = format!("{}/{}", dir_uuid, filename);

        let bucket = match get_s3_bucket().await {
            Ok(b) => b,
            Err(e) => {
                eprintln!("S3 bucket error: {}", e);
                continue;
            }
        };

        // Initiate multipart upload
        let response = match bucket
            .initiate_multipart_upload(&s3_path, "application/octet-stream")
            .await
        {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Failed to initiate multipart upload: {}", e);
                continue;
            }
        };
        let upload_id = response.upload_id;

        let mut buffer = Vec::with_capacity(MIN_CHUNK_SIZE);
        let mut part_number = 1;
        let mut completed_parts = Vec::new();
        let mut current_file_size: u64 = 0; // Size for the current file

        // Stream chunks and upload as we go
        while let Some(chunk_result) = field.next().await {
            match chunk_result {
                Ok(chunk) => {
                    current_file_size += chunk.len() as u64;
                    total_upload_size += chunk.len() as u64; // Accumulate total size

                    if total_upload_size > MAX_UPLOAD_SIZE_BYTES {
                        // Abort current file's S3 upload if overall limit exceeded
                        let _ = bucket.abort_upload(&s3_path, &upload_id).await;
                        return Ok(HttpResponse::BadRequest().json(json!({
                            "error": format!("Total upload size exceeded. Maximum allowed is {} GB.", MAX_UPLOAD_SIZE_BYTES / (1024 * 1024 * 1024))
                        })));
                    }

                    buffer.extend_from_slice(&chunk);

                    // Upload part when buffer is full
                    if buffer.len() >= MIN_CHUNK_SIZE {
                        let part_data =
                            std::mem::replace(&mut buffer, Vec::with_capacity(MIN_CHUNK_SIZE));
                        match bucket
                            .put_multipart_chunk(part_data, &s3_path, part_number, &upload_id, "")
                            .await
                        {
                            Ok(part) => {
                                completed_parts.push(part);
                                part_number += 1;
                                println!("Uploaded part {} for {}", part_number - 1, filename);
                            }
                            Err(e) => {
                                let _ = bucket.abort_upload(&s3_path, &upload_id).await;
                                eprintln!("S3 chunk upload failed: {}", e);
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    let _ = bucket.abort_upload(&s3_path, &upload_id).await;
                    eprintln!("Stream error: {}", e);
                    break;
                }
            }
        }

        // Upload remaining buffer as final part
        if !buffer.is_empty() {
            match bucket
                .put_multipart_chunk(buffer, &s3_path, part_number, &upload_id, "")
                .await
            {
                Ok(part) => {
                    completed_parts.push(part);
                }
                Err(e) => {
                    let _ = bucket.abort_upload(&s3_path, &upload_id).await;
                    eprintln!("S3 final chunk upload failed: {}", e);
                    continue;
                }
            }
        }

        // Complete multipart upload
        if let Err(e) = bucket
            .complete_multipart_upload(&s3_path, &upload_id, completed_parts)
            .await
        {
            eprintln!("Failed to complete multipart upload: {}", e);
            continue;
        }

        println!("Successfully uploaded {} to S3", filename);
        file_details.push(FileDetail {
            name: filename.clone(), // Clone filename for this usage
            size: current_file_size,
        });

        // Update user storage
        if let Err(e) =
            check_and_update_storage(user_id, current_file_size, &data, MAX_USER_STORAGE_BYTES)
                .await
        {
            // If storage update fails, consider aborting this file's upload as well or returning an error
            eprintln!(
                "Failed to update storage for user {} after uploading file {}: {}",
                user_id, filename, e
            );
            // Optionally, attempt to delete the file from S3 here to revert the partial success
            // For now, we'll just log and continue, but this is a point for error handling strategy review
            return Err(e); // Propagate the error back to the client
        }
    }

    let mut file_model_for_files_update: files::ActiveModel = file_model_with_url.into();
    file_model_for_files_update.files = Set(Some(json!(file_details)));
    file_model_for_files_update.files_count = Set(file_count as i32);
    file_model_for_files_update.total_size = Set(total_upload_size as i64);
    file_model_for_files_update
        .update(conn)
        .await
        .map_err(|e| {
            eprintln!("Error updating file model with file details: {}", e);
            actix_web::error::ErrorInternalServerError("Failed to update file record with details")
        })?;

    // --- Start: Add StatEvent logging ---

    // Log DIRECTORY event
    let directory_event = stat_events::ActiveModel {
        event_type: Set(EVENT_TYPE_DIRECTORY.to_string()),
        value_changed: Set(Some(1)), // 1 directory per upload
        ..Default::default()
    };
    if let Err(e) = directory_event.insert(conn).await {
        eprintln!("Error inserting DIRECTORY StatEvent: {}", e);
        // Do not return error to client, as the upload itself was successful.
        // This is a background stat update.
    }

    // Log FILE event
    let file_event = stat_events::ActiveModel {
        event_type: Set(EVENT_TYPE_FILE.to_string()),
        value_changed: Set(Some(file_count as i64)), // N files uploaded
        ..Default::default()
    };
    if let Err(e) = file_event.insert(conn).await {
        eprintln!("Error inserting FILE StatEvent: {}", e);
    }

    // Log STORAGE event
    let storage_event = stat_events::ActiveModel {
        event_type: Set(EVENT_TYPE_STORAGE.to_string()),
        value_changed: Set(Some(total_upload_size as i64)), // N bytes of storage used
        ..Default::default()
    };
    if let Err(e) = storage_event.insert(conn).await {
        eprintln!("Error inserting STORAGE StatEvent: {}", e);
    }

    // --- End: Add StatEvent logging ---

    // --- Start: Update Aggregate Stats ---
    // Fetch current aggregate stats
    let current_aggregate_stats = aggregate_stats::Entity::find_by_id(1)
        .one(conn)
        .await
        .map_err(|e| {
            eprintln!("Database error fetching aggregate stats: {}", e);
            actix_web::error::ErrorInternalServerError("Failed to fetch aggregate stats")
        })?
        .unwrap_or_else(|| aggregate_stats::Model { // Provide a default if no record exists
            id: 1,
            total_directories: 0,
            total_files_uploaded: 0,
            total_storage_used: 0,
            total_users: 0,
            total_views: 0,
            users_registered: 0,
            updated_at: chrono::Utc::now().fixed_offset(),
        });

                    let mut aggregate_stats_active_model: aggregate_stats::ActiveModel = current_aggregate_stats.into();
                    aggregate_stats_active_model.total_directories = Set(aggregate_stats_active_model.total_directories.unwrap() + 1);
                    aggregate_stats_active_model.total_files_uploaded = Set(aggregate_stats_active_model.total_files_uploaded.unwrap() + file_count as i64);
                    aggregate_stats_active_model.total_storage_used = Set(aggregate_stats_active_model.total_storage_used.unwrap() + total_upload_size as i64);
                    aggregate_stats_active_model.updated_at = Set(chrono::Utc::now().fixed_offset());    if let Err(e) = aggregate_stats_active_model.update(conn).await {
        eprintln!("Error updating aggregate stats for upload: {}", e);
    }
    // --- End: Update Aggregate Stats ---

    Ok(HttpResponse::Ok().json(json!({ "redirect_url": format!("/view/{}", dir_uuid) })))
}
