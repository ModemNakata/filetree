use crate::AppState;
use crate::entities::{aggregate_stats, stat_events, users};
use actix_web::{
    HttpRequest, HttpResponse, Responder,
    cookie::time::{self, Duration},
    post, web,
};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use cookie::{Cookie, CookieJar, SameSite};
use log::{debug, error};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, Set};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

const EVENT_TYPE_USER_REGISTERED: &str = "USER_REGISTERED";

#[post("/api/auth/claim")]
pub async fn claim_account(
    req: HttpRequest,
    app_state: web::Data<AppState>,
    auth_request: web::Json<AuthRequest>,
) -> impl Responder {
    let conn = &app_state.conn;
    let secret_key = &app_state.secret_key;

    let user_id_from_cookie: Option<i32> = {
        let mut extracted_id: Option<i32> = None;
        debug!("Attempting to extract user ID from 'fit-session' cookie.");

        let session_cookie_option = req.cookie("fit-session");
        debug!(
            "req.cookie(\"fit-session\") result: {:?}",
            session_cookie_option.is_some()
        );

        if let Some(session_cookie_req) = session_cookie_option {
            // Renamed to avoid shadowing
            debug!("'fit-session' cookie found. Attempting to create private_jar.");
            let mut jar = CookieJar::new(); // Create a mutable CookieJar
            jar.add_original(session_cookie_req.clone()); // Add the original cookie to it
            let private_jar = jar.private_mut(secret_key); // Then create the private_mut jar

            let decrypted_cookie_option = private_jar.get("fit-session");
            debug!(
                "private_jar.get(\"fit-session\") result: {:?}",
                decrypted_cookie_option.is_some()
            );

            if let Some(decrypted_cookie) = decrypted_cookie_option {
                let cookie_value = decrypted_cookie.value();
                debug!(
                    "Cookie decrypted. Value: '{}'. Attempting to parse as i32.",
                    cookie_value
                );
                match cookie_value.parse::<i32>() {
                    Ok(id_str) => {
                        extracted_id = Some(id_str);
                        debug!("Successfully parsed cookie ID: {}.", id_str);
                    }
                    Err(e) => {
                        error!(
                            "Failed to parse cookie value '{}' as i32: {}",
                            cookie_value, e
                        );
                    }
                }
            } else {
                debug!(
                    "Decryption of 'fit-session' cookie failed (private_jar.get returned None). Key mismatch?"
                );
            }
        } else {
            debug!("'fit-session' cookie not found in request.");
        }
        extracted_id
    };

    debug!("Final user_id_from_cookie: {:?}", user_id_from_cookie);

    // Use a placeholder if no valid user ID found in cookie, so DB lookup always happens.
    // A non-existent ID (like 0 if IDs start from 1) will ensure the user is not found in DB.
    let user_id_to_lookup = user_id_from_cookie.unwrap_or(0); // Assuming user IDs start from 1
    debug!(
        "user_id_to_lookup (after unwrap_or(0)): {}",
        user_id_to_lookup
    );

    let username = auth_request.username.trim();
    let password = auth_request.password.trim();

    if username.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({ "message": "Username and password cannot be empty." }));
    }

    // Check if username is already taken (this part remains the same)
    let existing_user = match users::Entity::find()
        .filter(users::Column::Username.eq(username))
        .one(conn)
        .await
    {
        Ok(result) => result,
        Err(e) => {
            error!("Database error checking for existing username: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    if existing_user.is_some() {
        return HttpResponse::Conflict()
            .json(serde_json::json!({ "message": "Username already taken." }));
    }

    // Lookup user in DB using the ID (either from cookie or placeholder)
    debug!(
        "Attempting to find user in DB with ID: {}",
        user_id_to_lookup
    );
    let user = match users::Entity::find_by_id(user_id_to_lookup).one(conn).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            // This now handles both: ID from cookie not in DB, AND placeholder ID not in DB.
            return HttpResponse::NotFound().json(
                serde_json::json!({ "message": "No active anonymous session found for claiming." }),
            );
        }
        Err(e) => {
            error!(
                "Database error finding user for ID {}: {}",
                user_id_to_lookup, e
            );
            return HttpResponse::InternalServerError().finish();
        }
    };

    // Check if the found user is anonymous
    if !user.is_anonymous {
        return HttpResponse::BadRequest().json(serde_json::json!({ "message": "Account associated with session is already registered." }));
    }

    // Hash the password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = match argon2.hash_password(password.as_bytes(), &salt) {
        Ok(hash) => hash.to_string(),
        Err(e) => {
            error!("Password hashing failed: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    // Update the anonymous user
    let mut user_active_model: users::ActiveModel = user.into_active_model();
    user_active_model.username = Set(username.to_string());
    user_active_model.password_hash = Set(Some(password_hash));
    user_active_model.is_anonymous = Set(false);

    match user_active_model.update(conn).await {
        Ok(_) => {
            // --- Start: Update Aggregate Stats for USER registration ---
            let current_aggregate_stats = match aggregate_stats::Entity::find_by_id(1)
                .one(conn)
                .await
            {
                Ok(Some(stats)) => stats,
                _ => {
                    error!(
                        "Aggregate stats record not found or error fetching for user registration. Skipping update."
                    );
                    // Continue without updating aggregate stats to avoid blocking user registration
                    return HttpResponse::Ok().json(
                        serde_json::json!({ "message": "Account successfully registered." }),
                    );
                }
            };

            let mut aggregate_stats_active_model: aggregate_stats::ActiveModel =
                current_aggregate_stats.clone().into_active_model();
            aggregate_stats_active_model.users_registered =
                Set(current_aggregate_stats.users_registered + 1);
            aggregate_stats_active_model.updated_at = Set(chrono::Utc::now().fixed_offset());

            if let Err(e) = aggregate_stats_active_model.update(conn).await {
                error!(
                    "Error updating aggregate stats for new user registration: {}",
                    e
                );
            }
            // --- End: Update Aggregate Stats for USER registration ---

            // add registration event for 24h stats
            let registration_event = stat_events::ActiveModel {
                event_type: Set(EVENT_TYPE_USER_REGISTERED.to_string()),
                value_changed: Set(Some(1)), // 1 new registration
                ..Default::default()
            };
            if let Err(e) = registration_event.insert(conn).await {
                eprintln!("Error inserting REGISTRATION StatEvent: {}", e);
            }

            HttpResponse::Ok()
                .json(serde_json::json!({ "message": "Account successfully registered." }))
        }
        Err(e) => {
            error!("Database error updating user for claim: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[post("/api/auth/login")]
pub async fn login(
    _req: HttpRequest, // Need HttpRequest to modify cookies
    app_state: web::Data<AppState>,
    auth_request: web::Json<AuthRequest>,
) -> impl Responder {
    let conn = &app_state.conn;
    let secret_key = &app_state.secret_key;

    let username = auth_request.username.trim();
    let password = auth_request.password.trim();

    if username.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({ "message": "Username and password cannot be empty." }));
    }

    let user = match users::Entity::find()
        .filter(users::Column::Username.eq(username))
        .one(conn)
        .await
    {
        Ok(result) => match result {
            Some(u) => u,
            None => {
                return HttpResponse::Unauthorized()
                    .json(serde_json::json!({ "message": "Invalid username or password." }));
            }
        },
        Err(e) => {
            error!("Database error finding user for login: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let password_hash: String = match user.password_hash {
        Some(hash) => hash,
        None => {
            // User exists but has no password (e.g., an anonymous account that wasn't claimed yet)
            return HttpResponse::Unauthorized()
                .json(serde_json::json!({ "message": "Invalid username or password." }));
        }
    };

    // Verify password
    let parsed_hash = match PasswordHash::new(password_hash.as_str()) {
        Ok(hash) => hash,
        Err(e) => {
            error!("Error parsing stored password hash: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let argon2 = Argon2::default();
    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(_) => {
            // Password is correct, establish session
            let mut jar = CookieJar::new();
            let mut private_jar = jar.private_mut(secret_key);

            let mut secure_cookie = Cookie::new("fit-session", user.id.to_string());
            secure_cookie.set_path("/");
            secure_cookie.set_http_only(true);
            secure_cookie.set_same_site(SameSite::Lax);
            secure_cookie.set_expires(time::OffsetDateTime::now_utc() + Duration::days(365));
            private_jar.add(secure_cookie);

            let mut public_cookie = Cookie::new("fit-session-present", "1");
            public_cookie.set_path("/");
            public_cookie.set_same_site(SameSite::Lax);
            public_cookie.set_expires(time::OffsetDateTime::now_utc() + Duration::days(365));
            jar.add_original(public_cookie);

            let mut response =
                HttpResponse::Ok().json(serde_json::json!({ "message": "Login successful." }));
            for cookie in jar.iter() {
                response.add_cookie(cookie).unwrap();
            }
            response
        }
        Err(_) => HttpResponse::Unauthorized()
            .json(serde_json::json!({ "message": "Invalid username or password." })),
    }
}
