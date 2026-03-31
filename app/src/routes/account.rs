use actix_web::{Error, HttpRequest, HttpResponse, get, web};
use askama::Template;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};

use crate::{
    AppState,
    entities::{files, users},
};

fn redirect_no_cache(location: &str) -> HttpResponse {
    HttpResponse::Found()
        .append_header(("Location", location))
        .append_header((
            "Cache-Control",
            "no-store, no-cache, must-revalidate, proxy-revalidate",
        ))
        .finish()
}

#[derive(Template)]
#[template(path = "account.html")]
struct AccountTemplate {
    date_joined: String,
    username: String,
    storage_percentage: u8,
    storage_used: String,
    storage_free: String,
    uploaded_count: u64,
    guest_session: bool,
}

#[get("/account")]
pub async fn account_page(
    req: HttpRequest,
    data: web::Data<AppState>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let secret_key = &data.secret_key;

    // Extract session cookie
    let session_cookie = match req.cookie("fit-session") {
        Some(cookie) => cookie,
        None => {
            return Ok(redirect_no_cache("/"));
        }
    };

    // Decrypt user_id from cookie
    let mut jar = cookie::CookieJar::new();
    jar.add_original(session_cookie);
    let private_jar = jar.private_mut(secret_key);

    let decrypted_cookie = match private_jar.get("fit-session") {
        Some(cookie) => cookie,
        None => {
            return Ok(redirect_no_cache("/"));
        }
    };

    let user_id: i32 = match decrypted_cookie.value().parse() {
        Ok(id) => id,
        Err(_e) => {
            return Ok(redirect_no_cache("/"));
        }
    };

    // Database lookup
    let user = match users::Entity::find_by_id(user_id).one(conn).await {
        Ok(Some(user)) => user,
        _ => {
            return Ok(redirect_no_cache("/"));
        }
    };

    let const_total_storage_bytes: i64 = 10 * 1024 * 1024 * 1024; // 10 GB in bytes
    let storage_used_bytes = user.storage_used;
    let storage_free_bytes = const_total_storage_bytes - storage_used_bytes;
    let storage_percentage = if const_total_storage_bytes > 0 {
        ((storage_used_bytes as f64 / const_total_storage_bytes as f64) * 100.0) as u8
    } else {
        0
    };

    let format_bytes = |bytes: i64| -> String {
        let gb = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        format!("{:.2} GB", gb)
    };

    let storage_used_str = format_bytes(storage_used_bytes);
    let storage_free_str = format_bytes(storage_free_bytes);

    let date_joined = user.created_at.format("%B %d, %Y").to_string();

    // Fetch uploaded items
    let uploaded_count = files::Entity::find()
        .filter(files::Column::UserId.eq(user_id))
        .count(conn)
        .await
        .map_err(|e| {
            eprintln!("Database error counting uploaded files: {}", e);
            actix_web::error::ErrorInternalServerError("Failed to count uploaded files")
        })?;

    // info!("=== RENDERING ACCOUNT PAGE ===");
    let html = AccountTemplate {
        date_joined,
        username: user.username,
        storage_percentage,
        storage_used: storage_used_str,
        storage_free: storage_free_str,
        uploaded_count,
        guest_session: user.is_anonymous,
    }
    .render()
    .expect("account template failed to render");

    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}
