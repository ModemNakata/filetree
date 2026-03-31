use crate::AppState;
use crate::entities::files;
use actix_web::{Error, HttpRequest, HttpResponse, get, web};
use askama::Template;
use base62;
use cookie::CookieJar;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use uuid::Uuid;

// Helper function to format bytes into human-readable units
fn format_bytes(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

    if bytes == 0 {
        return "0 B".to_string();
    }

    let bytes = bytes as f64;
    let magnitude = (bytes.ln() / 1024_f64.ln()).floor() as usize;
    let magnitude = magnitude.min(UNITS.len() - 1);

    let value = bytes / 1024_f64.powi(magnitude as i32);

    if magnitude == 0 {
        format!("{} {}", value as i64, UNITS[magnitude])
    } else {
        format!("{:.2} {}", value, UNITS[magnitude])
    }
}

// Helper function to format file count with proper pluralization
fn format_file_count(count: i32) -> String {
    if count == 1 {
        "1 file".to_string()
    } else {
        format!("{} files", count)
    }
}

#[derive(Template)]
#[template(path = "view.html")]
struct ViewTemplate<'a> {
    dir_uuid: &'a str,
    upload_date_short: &'a str,
    upload_filenames_truncated: &'a str,
    // upload_date_long: &'a str,
    short_url: &'a str,
    is_private: bool,
    short_url_enabled: bool,
    is_owner: bool,
    total_size: &'a str,
    files_count: &'a str,
    views: &'a str,
}

fn get_user_id_from_request(req: &HttpRequest, secret_key: &cookie::Key) -> Option<i32> {
    let session_cookie = req.cookie("fit-session")?;
    let mut jar = CookieJar::new();
    jar.add_original(session_cookie);
    let private_jar = jar.private_mut(secret_key);
    let decrypted_cookie = private_jar.get("fit-session")?;
    decrypted_cookie.value().parse().ok()
}

#[get("/$/{item_base62}")]
pub async fn view_item_short_url(
    _req: HttpRequest,
    data: web::Data<AppState>,
    view_path_data: web::Path<String>,
) -> Result<HttpResponse, Error> {
    let item_base62 = view_path_data.into_inner();
    let conn = &data.conn;

    let id = match base62::decode(&item_base62) {
        Ok(num) => num as i64,
        Err(_) => return Ok(HttpResponse::NotFound().finish()),
    };

    if let Some(file_model) = files::Entity::find_by_id(id).one(conn).await.unwrap() {
        // Check if short URL is enabled
        if !file_model.short_url_enabled {
            return Ok(HttpResponse::NotFound().finish());
        }

        let dir_uuid = file_model.dir_uuid4.to_string();
        let upload_date_short = file_model.created_at.format("%m/%d/%y").to_string();
        // let upload_date_long = file_model.created_at.format("%B %d, %Y").to_string();
        let short_url = format!("/$/{}", item_base62);

        let total_size = format_bytes(file_model.total_size);
        let files_count = format_file_count(file_model.files_count);
        let views = file_model.views.to_string();

        let upload_filenames_truncated = if let Some(json_files) = &file_model.files {
            let empty_vec = vec![];
            let names: Vec<&str> = json_files
                .as_array()
                .unwrap_or(&empty_vec)
                .iter()
                .filter_map(|f| f.get("name").and_then(|n| n.as_str()))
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

        let html = ViewTemplate {
            dir_uuid: Box::leak(dir_uuid.into_boxed_str()),
            upload_date_short: Box::leak(upload_date_short.into_boxed_str()),
            upload_filenames_truncated: Box::leak(upload_filenames_truncated.into_boxed_str()),
            // upload_date_long: Box::leak(upload_date_long.into_boxed_str()),
            short_url: Box::leak(short_url.into_boxed_str()),
            is_private: file_model.is_private,
            short_url_enabled: file_model.short_url_enabled,
            is_owner: false,
            total_size: Box::leak(total_size.into_boxed_str()),
            files_count: Box::leak(files_count.into_boxed_str()),
            views: Box::leak(views.into_boxed_str()),
        }
        .render()
        .expect("view template");

        Ok(HttpResponse::Ok().content_type("text/html").body(html))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}

#[get("/view/{item_dir_uuid4}")]
pub async fn view_item(
    req: HttpRequest,
    data: web::Data<AppState>,
    view_path_data: web::Path<String>,
) -> Result<HttpResponse, Error> {
    let dir_uuid4 = view_path_data.into_inner();
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    let parsed_uuid = match Uuid::parse_str(&dir_uuid4) {
        Ok(uuid) => uuid,
        Err(_) => return Ok(HttpResponse::NotFound().finish()),
    };

    if let Some(file_model) = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(parsed_uuid))
        .one(conn)
        .await
        .unwrap()
    {
        let current_user_id = get_user_id_from_request(&req, secret_key);
        let is_owner = current_user_id.map_or(false, |user_id| file_model.user_id == user_id);

        // If not owner and item is private, deny access
        if !is_owner && file_model.is_private {
            return Ok(HttpResponse::Forbidden().finish());
        }

        // Prepare template data
        let dir_uuid = file_model.dir_uuid4.to_string();
        let upload_date_short = file_model.created_at.format("%m/%d/%y").to_string();
        // let upload_date_long = file_model.created_at.format("%B %d, %Y").to_string();
        let short_url = if let Some(url_base62) = &file_model.url_base62 {
            format!("/$/{}", url_base62)
        } else {
            String::new()
        };
        let total_size = format_bytes(file_model.total_size);
        let files_count = format_file_count(file_model.files_count);
        let views = file_model.views.to_string();

        let upload_filenames_truncated = if let Some(json_files) = &file_model.files {
            let empty_vec = vec![];
            let names: Vec<&str> = json_files
                .as_array()
                .unwrap_or(&empty_vec)
                .iter()
                .filter_map(|f| f.get("name").and_then(|n| n.as_str()))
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

        let html = ViewTemplate {
            dir_uuid: Box::leak(dir_uuid.into_boxed_str()),
            upload_date_short: Box::leak(upload_date_short.into_boxed_str()),
            upload_filenames_truncated: Box::leak(upload_filenames_truncated.into_boxed_str()),
            // upload_date_long: Box::leak(upload_date_long.into_boxed_str()),
            short_url: Box::leak(short_url.into_boxed_str()),
            is_private: file_model.is_private,
            short_url_enabled: file_model.short_url_enabled,
            is_owner,
            total_size: Box::leak(total_size.into_boxed_str()),
            files_count: Box::leak(files_count.into_boxed_str()),
            views: Box::leak(views.into_boxed_str()),
        }
        .render()
        .expect("view template");

        Ok(HttpResponse::Ok().content_type("text/html").body(html))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}
