use crate::AppState;
use crate::entities::files;
use crate::entities::users;
use crate::entities::stat_events;
use crate::entities::aggregate_stats;
use actix_web::{Error, HttpRequest, HttpResponse, post, web};
use cookie::CookieJar;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::error::S3Error;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use std::env;
use uuid::Uuid;

// Constants for StatEvent types
const EVENT_TYPE_DIRECTORY: &str = "DIRECTORY";
const EVENT_TYPE_FILE: &str = "FILE";
const EVENT_TYPE_STORAGE: &str = "STORAGE";

#[derive(Deserialize)]
pub struct ToggleRequest {
    pub dir_uuid: String,
}

#[derive(Serialize)]
pub struct ToggleResponse {
    pub success: bool,
    pub message: String,
}

fn get_user_id_from_request(req: &HttpRequest, secret_key: &cookie::Key) -> Option<i32> {
    let session_cookie = req.cookie("fit-session")?;
    let mut jar = CookieJar::new();
    jar.add_original(session_cookie);
    let private_jar = jar.private_mut(secret_key);
    let decrypted_cookie = private_jar.get("fit-session")?;
    decrypted_cookie.value().parse().ok()
}

#[post("/api/toggle-visibility")]
pub async fn toggle_visibility(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<ToggleRequest>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    let user_id = match get_user_id_from_request(&req, secret_key) {
        Some(id) => id,
        None => {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "Not authenticated".to_string(),
            }));
        }
    };

    let parsed_uuid = match Uuid::parse_str(&payload.dir_uuid) {
        Ok(uuid) => uuid,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ToggleResponse {
                success: false,
                message: "Invalid UUID".to_string(),
            }));
        }
    };

    if let Some(file_model) = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(parsed_uuid))
        .one(conn)
        .await
        .unwrap()
    {
        if file_model.user_id != user_id {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "You don't own this item".to_string(),
            }));
        }

        let is_private = file_model.is_private;
        let mut active_model: files::ActiveModel = file_model.into();
        active_model.is_private = Set(!is_private);

        match active_model.update(conn).await {
            Ok(_) => Ok(HttpResponse::Ok().json(ToggleResponse {
                success: true,
                message: "Visibility toggled successfully".to_string(),
            })),
            Err(_) => Ok(HttpResponse::InternalServerError().json(ToggleResponse {
                success: false,
                message: "Failed to update visibility".to_string(),
            })),
        }
    } else {
        Ok(HttpResponse::NotFound().json(ToggleResponse {
            success: false,
            message: "Item not found".to_string(),
        }))
    }
}

#[post("/api/toggle-short-url")]
pub async fn toggle_short_url(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<ToggleRequest>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    let user_id = match get_user_id_from_request(&req, secret_key) {
        Some(id) => id,
        None => {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "Not authenticated".to_string(),
            }));
        }
    };

    let parsed_uuid = match Uuid::parse_str(&payload.dir_uuid) {
        Ok(uuid) => uuid,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ToggleResponse {
                success: false,
                message: "Invalid UUID".to_string(),
            }));
        }
    };

    if let Some(file_model) = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(parsed_uuid))
        .one(conn)
        .await
        .unwrap()
    {
        if file_model.user_id != user_id {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "You don't own this item".to_string(),
            }));
        }

        let short_url_enabled = file_model.short_url_enabled;
        let mut active_model: files::ActiveModel = file_model.into();
        active_model.short_url_enabled = Set(!short_url_enabled);

        match active_model.update(conn).await {
            Ok(_) => Ok(HttpResponse::Ok().json(ToggleResponse {
                success: true,
                message: "Short URL setting toggled successfully".to_string(),
            })),
            Err(_) => Ok(HttpResponse::InternalServerError().json(ToggleResponse {
                success: false,
                message: "Failed to update short URL setting".to_string(),
            })),
        }
    } else {
        Ok(HttpResponse::NotFound().json(ToggleResponse {
            success: false,
            message: "Item not found".to_string(),
        }))
    }
}

async fn get_s3_bucket() -> Result<Box<Bucket>, S3Error> {
    let access_key = env::var("S3_ACCESS_KEY");
    let secret_key = env::var("S3_SECRET_KEY");

    let credentials = if let (Ok(access), Ok(secret)) = (access_key, secret_key) {
        Credentials::new(Some(&access), Some(&secret), None, None, None).unwrap()
    } else {
        Credentials::new(
            Some(&env::var("S3_ACCESS_KEY").unwrap()),
            Some(&env::var("S3_SECRET_KEY").unwrap()),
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

#[post("/api/delete-item")]
pub async fn delete_item(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<ToggleRequest>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    let user_id = match get_user_id_from_request(&req, secret_key) {
        Some(id) => id,
        None => {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "Not authenticated".to_string(),
            }));
        }
    };

    let parsed_uuid = match Uuid::parse_str(&payload.dir_uuid) {
        Ok(uuid) => uuid,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ToggleResponse {
                success: false,
                message: "Invalid UUID".to_string(),
            }));
        }
    };

    if let Some(file_model) = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(parsed_uuid))
        .one(conn)
        .await
        .unwrap()
    {
        if file_model.user_id != user_id {
            return Ok(HttpResponse::Forbidden().json(ToggleResponse {
                success: false,
                message: "You don't own this item".to_string(),
            }));
        }

        // ... existing S3 deletion logic ...

        let dir_uuid_str = file_model.dir_uuid4.to_string();
        let mut total_file_size = 0;
        let mut file_count = 0; // Declare file_count here

        if let Some(json_files) = &file_model.files {
            if let Some(files_array) = json_files.as_array() {
                file_count = files_array.len();
                total_file_size = files_array
                    .iter()
                    .filter_map(|f| f.get("size").and_then(|s| s.as_u64()))
                    .sum::<u64>();

                // Delete files from S3
                if let Ok(bucket) = get_s3_bucket().await {
                    for file_obj in files_array {
                        if let Some(filename) = file_obj.get("name").and_then(|n| n.as_str()) {
                            let s3_path = format!("{}/{}", dir_uuid_str, filename);
                            let _ = bucket.delete_object(&s3_path).await; // Log error if needed
                        }
                    }
                }
            }
        }

        if let Err(e) = files::Entity::delete_by_id(file_model.id).exec(conn).await {
            eprintln!("Error deleting item from database: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ToggleResponse {
                success: false,
                message: "Failed to delete item from database".to_string(),
            }));
        }

        // Update user's storage used
        if let Some(user) = users::Entity::find_by_id(user_id).one(conn).await.unwrap() {
            let new_storage_used = (user.storage_used as i64).saturating_sub(total_file_size as i64);
            let mut user_model: users::ActiveModel = user.into();
            user_model.storage_used = Set(new_storage_used);
            let _ = user_model.update(conn).await; // Log error if needed
        }

        // --- Start: Add StatEvent logging for deletion ---

        // Log DIRECTORY event (negative)
        let directory_event = stat_events::ActiveModel {
            event_type: Set(EVENT_TYPE_DIRECTORY.to_string()),
            value_changed: Set(Some(-1)), // -1 directory per deletion
            ..Default::default()
        };
        if let Err(e) = directory_event.insert(conn).await {
            eprintln!("Error inserting negative DIRECTORY StatEvent: {}", e);
        }

        // Log FILE event (negative)
        let file_event = stat_events::ActiveModel {
            event_type: Set(EVENT_TYPE_FILE.to_string()),
            value_changed: Set(Some(-(file_count as i64))), // -N files
            ..Default::default()
        };
        if let Err(e) = file_event.insert(conn).await {
            eprintln!("Error inserting negative FILE StatEvent: {}", e);
        }

        // Log STORAGE event (negative)
        let storage_event = stat_events::ActiveModel {
            event_type: Set(EVENT_TYPE_STORAGE.to_string()),
            value_changed: Set(Some(-(total_file_size as i64))), // -N bytes
            ..Default::default()
        };
        if let Err(e) = storage_event.insert(conn).await {
            eprintln!("Error inserting negative STORAGE StatEvent: {}", e);
        }

        // --- End: Add StatEvent logging for deletion ---

        // --- Start: Update Aggregate Stats for deletion ---
        let current_aggregate_stats = aggregate_stats::Entity::find_by_id(1)
            .one(conn)
            .await
            .map_err(|e| {
                eprintln!("Database error fetching aggregate stats for deletion: {}", e);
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
        aggregate_stats_active_model.total_directories = Set(aggregate_stats_active_model.total_directories.unwrap().saturating_sub(1));
        aggregate_stats_active_model.total_files_uploaded = Set(aggregate_stats_active_model.total_files_uploaded.unwrap().saturating_sub(file_count as i64));
        aggregate_stats_active_model.total_storage_used = Set(aggregate_stats_active_model.total_storage_used.unwrap().saturating_sub(total_file_size as i64));
        aggregate_stats_active_model.updated_at = Set(chrono::Utc::now().fixed_offset());

        if let Err(e) = aggregate_stats_active_model.update(conn).await {
            eprintln!("Error updating aggregate stats for deletion: {}", e);
        }
        // --- End: Update Aggregate Stats for deletion ---

        Ok(HttpResponse::Ok().json(ToggleResponse {
            success: true,
            message: "Item deleted successfully".to_string(),
        }))
    } else {
        Ok(HttpResponse::NotFound().json(ToggleResponse {
            success: false,
            message: "Item not found".to_string(),
        }))
    }
}
