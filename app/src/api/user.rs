use actix_web::{Error, HttpRequest, HttpResponse, get, web};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serde::Serialize;

use crate::{
    AppState,
    entities::{files, users},
};

#[derive(Clone, Serialize)]
struct UploadedItem {
    created_at: String,
    file_count: usize,
    file_size_mb_formatted: String,
    file_names: String,
    dir_uuid: String,
}

#[get("/api/my_uploads")]
pub async fn get_uploaded_items(
    req: HttpRequest,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    // Extract session cookie
    let session_cookie = match req.cookie("fit-session") {
        Some(cookie) => cookie,
        None => {
            return Ok(HttpResponse::Forbidden().into());
        }
    };

    // Decrypt user_id from cookie
    let mut jar = cookie::CookieJar::new();
    jar.add_original(session_cookie);
    let private_jar = jar.private_mut(secret_key);

    let decrypted_cookie = match private_jar.get("fit-session") {
        Some(cookie) => cookie,
        None => {
            return Ok(HttpResponse::Unauthorized().into());
        }
    };

    let user_id: i32 = match decrypted_cookie.value().parse() {
        Ok(id) => {
            // info!("Extracted user_id: {}", id);
            id
        }
        Err(_e) => {
            // warn!("Failed to parse user_id: {}. Redirecting to /", e);
            return Ok(HttpResponse::BadRequest().into());
        }
    };

    // Database lookup
    let user = match users::Entity::find_by_id(user_id).one(conn).await {
        Ok(Some(user)) => {
            // info!("User found in database: {}", user.username);
            user
        }
        _ => {
            // warn!("User NOT found in database! Redirecting to /");
            return Ok(HttpResponse::BadRequest().into());
        }
    };

    // Fetch uploaded items
    let file_records: Vec<files::Model> = files::Entity::find()
        .filter(files::Column::UserId.eq(user.id))
        .order_by_desc(files::Column::Id)
        .all(conn)
        .await
        .unwrap_or_default();

    let mut items = Vec::new();
    for file_record in file_records {
        let file_count = if let Some(json_files) = &file_record.files {
            json_files.as_array().map(|arr| arr.len()).unwrap_or(0)
        } else {
            0
        };

        let file_size_bytes = if let Some(json_files) = &file_record.files {
            json_files
                .as_array()
                .unwrap_or(&vec![])
                .iter()
                .filter_map(|f: &serde_json::Value| f.get("size").and_then(|s| s.as_u64()))
                .sum::<u64>() as f64
                / (1024.0 * 1024.0)
        } else {
            0.0
        };

        let file_names = if let Some(json_files) = &file_record.files {
            let empty_vec = vec![];
            let names: Vec<&str> = json_files
                .as_array()
                .unwrap_or(&empty_vec)
                .iter()
                .filter_map(|f: &serde_json::Value| f.get("name").and_then(|n| n.as_str()))
                .collect();
            let truncated = names.iter().take(3).copied().collect::<Vec<_>>().join(", ");
            if names.len() > 3 {
                format!("{}...", truncated)
            } else {
                truncated
            }
        } else {
            String::new()
        };

        let created_at = file_record.created_at.format("%B %d, %Y").to_string();
        let dir_uuid = file_record.dir_uuid4.to_string();

        items.push(UploadedItem {
            created_at,
            file_count,
            file_size_mb_formatted: format!("{:.1}", file_size_bytes),
            file_names,
            dir_uuid,
        });
    }

    Ok(HttpResponse::Ok().json(items))
}
