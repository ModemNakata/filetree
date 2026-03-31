use crate::AppState;
use crate::entities::users;
use actix_web::{HttpRequest, HttpResponse, Responder, web};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use cookie::CookieJar;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, Set};
use serde::Deserialize;
use serde_json;

#[derive(Deserialize)]
pub struct ChangeUsernameRequest {
    #[serde(rename = "newUsername")]
    pub new_username: String,
    #[serde(rename = "currentPassword")]
    pub current_password: String, // Require current password for security
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    #[serde(rename = "oldPassword")]
    pub old_password: String,
    #[serde(rename = "newPassword")]
    pub new_password: String,
}

/// Helper function to extract and verify user from session cookie
async fn get_user_from_session(
    req: &HttpRequest,
    app_state: &web::Data<AppState>,
) -> Option<users::Model> {
    let conn = &app_state.conn;
    let secret_key = &app_state.secret_key;

    // Extract session cookie
    let session_cookie = match req.cookie("fit-session") {
        Some(cookie) => cookie,
        None => {
            return None;
        }
    };

    // Decrypt user_id from cookie
    let mut jar = CookieJar::new();
    jar.add_original(session_cookie);
    let private_jar = jar.private_mut(secret_key);

    let decrypted_cookie = match private_jar.get("fit-session") {
        Some(cookie) => cookie,
        None => {
            return None;
        }
    };

    let user_id: i32 = match decrypted_cookie.value().parse() {
        Ok(id) => id,
        Err(_) => {
            return None;
        }
    };

    // Database lookup
    match users::Entity::find_by_id(user_id).one(conn).await {
        Ok(Some(user)) => Some(user),
        _ => None,
    }
}

/// Endpoint to change username
pub async fn change_username(
    req: HttpRequest,
    app_state: web::Data<AppState>,
    username_request: web::Json<ChangeUsernameRequest>,
) -> impl Responder {
    let conn = &app_state.conn;

    // Verify user session
    let user = match get_user_from_session(&req, &app_state).await {
        Some(user) => user,
        None => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "message": "Invalid session. Please log in."
            }));
        }
    };

    // Check if user is anonymous - anonymous users can't change username
    if user.is_anonymous {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "Anonymous users cannot change their username."
        }));
    }

    let new_username = username_request.new_username.trim();
    let current_password = username_request.current_password.trim();

    if new_username.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "New username cannot be empty."
        }));
    }

    if current_password.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "Current password cannot be empty."
        }));
    }

    // Check if the new username is the same as current
    if new_username == user.username {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "New username is the same as current username."
        }));
    }

    // Verify current password
    let stored_password_hash = match &user.password_hash {
        Some(hash) => hash,
        None => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "message": "User has no password set."
            }));
        }
    };

    let parsed_hash = match PasswordHash::new(stored_password_hash.as_str()) {
        Ok(hash) => hash,
        Err(e) => {
            log::error!("Error parsing stored password hash: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let argon2 = Argon2::default();
    match argon2.verify_password(current_password.as_bytes(), &parsed_hash) {
        Ok(_) => {
            // Current password is correct, proceed with changing the username
        }
        Err(_) => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "message": "Current password is incorrect."
            }));
        }
    }

    // Check if new username is already taken
    let existing_user = match users::Entity::find()
        .filter(users::Column::Username.eq(new_username))
        .one(conn)
        .await
    {
        Ok(result) => result,
        Err(e) => {
            log::error!("Database error checking for existing username: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    if existing_user.is_some() {
        return HttpResponse::Conflict().json(serde_json::json!({
            "message": "Username already taken."
        }));
    }

    // Update the username
    let mut user_active_model: users::ActiveModel = user.into_active_model();
    user_active_model.username = Set(new_username.to_string());

    match user_active_model.update(conn).await {
        Ok(updated_user) => HttpResponse::Ok().json(serde_json::json!({
            "message": "Username successfully changed.",
            "new_username": updated_user.username
        })),
        Err(e) => {
            log::error!("Database error updating username: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

/// Endpoint to change password
pub async fn change_password(
    req: HttpRequest,
    app_state: web::Data<AppState>,
    password_request: web::Json<ChangePasswordRequest>,
) -> impl Responder {
    let conn = &app_state.conn;

    // Verify user session
    let user = match get_user_from_session(&req, &app_state).await {
        Some(user) => user,
        None => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "message": "Invalid session. Please log in."
            }));
        }
    };

    // Check if user is anonymous - anonymous users can't change password
    if user.is_anonymous {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "Anonymous users cannot change their password."
        }));
    }

    let old_password = password_request.old_password.trim();
    let new_password = password_request.new_password.trim();

    if old_password.is_empty() || new_password.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "Current and new passwords cannot be empty."
        }));
    }

    // Check if new password is the same as current (optional validation)
    if old_password == new_password {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "message": "New password must be different from current password."
        }));
    }

    // Verify current password
    let stored_password_hash = match &user.password_hash {
        Some(hash) => hash,
        None => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "message": "User has no password set."
            }));
        }
    };

    let parsed_hash = match PasswordHash::new(stored_password_hash.as_str()) {
        Ok(hash) => hash,
        Err(e) => {
            log::error!("Error parsing stored password hash: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let argon2 = Argon2::default();
    match argon2.verify_password(old_password.as_bytes(), &parsed_hash) {
        Ok(_) => {
            // Current password is correct, proceed with changing the password
        }
        Err(_) => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "message": "Current password is incorrect."
            }));
        }
    }

    // Hash the new password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let new_password_hash = match argon2.hash_password(new_password.as_bytes(), &salt) {
        Ok(hash) => hash.to_string(),
        Err(e) => {
            log::error!("Password hashing failed: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    // Update the password
    let mut user_active_model: users::ActiveModel = user.into_active_model();
    user_active_model.password_hash = Set(Some(new_password_hash));

    match user_active_model.update(conn).await {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({
            "message": "Password successfully changed."
        })),
        Err(e) => {
            log::error!("Database error updating password: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
