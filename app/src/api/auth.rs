use crate::entities::{users, stat_events, aggregate_stats};
use crate::AppState;
use actix_web::{
    cookie::time::{self, Duration},
    post, web, HttpRequest, HttpResponse, Responder,
};
use cookie::{Cookie, CookieJar, SameSite};
use rand::{distributions::Alphanumeric, Rng};
use sea_orm::{ActiveModelTrait, DbErr, Set, EntityTrait};

const EVENT_TYPE_USER: &str = "USER"; // Add this constant

const MAX_RETRIES: u8 = 5;

#[post("/api/auth/session")]
pub async fn create_anonymous_session(
    _req: HttpRequest,
    app_state: web::Data<AppState>,
) -> impl Responder {
    let conn = &app_state.conn;

    let mut retries = 0;

    let user_model = loop {
        if retries >= MAX_RETRIES {
            return HttpResponse::InternalServerError().finish();
        }

        let rand_string: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(12)
            .map(char::from)
            .collect();
        let username = format!("Anonymous_{}", rand_string);

        let new_user = users::ActiveModel {
            username: Set(username),
            is_anonymous: Set(true),
            ..Default::default()
        };

        match new_user.insert(conn).await {
            Ok(model) => {
                // --- Start: Add StatEvent logging for USER ---
                let user_event = stat_events::ActiveModel {
                    event_type: Set(EVENT_TYPE_USER.to_string()),
                    value_changed: Set(Some(1)), // 1 new user
                    ..Default::default()
                };
                if let Err(e) = user_event.insert(conn).await {
                    eprintln!("Error inserting USER StatEvent: {}", e);
                    // Do not return error to client, as user creation was successful.
                }
                // --- End: Add StatEvent logging for USER ---

                // --- Start: Update Aggregate Stats for USER ---
                let current_aggregate_stats = match aggregate_stats::Entity::find_by_id(1)
                    .one(conn)
                    .await
                {
                    Ok(Some(stats)) => stats,
                    Ok(None) => {
                        eprintln!("Aggregate stats record not found. Initializing with default.");
                        aggregate_stats::Model {
                            id: 1,
                            total_directories: 0,
                            total_files_uploaded: 0,
                            total_storage_used: 0,
                            total_users: 0,
                            total_views: 0,
                            users_registered: 0,
                            updated_at: chrono::Utc::now().fixed_offset(),
                        }
                    },
                    Err(e) => {
                        eprintln!("Database error fetching aggregate stats for user creation: {}", e);
                        // Return default stats in case of a fetch error to avoid blocking user creation
                        aggregate_stats::Model {
                            id: 1,
                            total_directories: 0,
                            total_files_uploaded: 0,
                            total_storage_used: 0,
                            total_users: 0,
                            total_views: 0,
                            users_registered: 0,
                            updated_at: chrono::Utc::now().fixed_offset(),
                        }
                    }
                };

                let mut aggregate_stats_active_model: aggregate_stats::ActiveModel = current_aggregate_stats.into();
                aggregate_stats_active_model.total_users = Set(aggregate_stats_active_model.total_users.unwrap() + 1);
                aggregate_stats_active_model.updated_at = Set(chrono::Utc::now().fixed_offset());

                if let Err(e) = aggregate_stats_active_model.update(conn).await {
                    eprintln!("Error updating aggregate stats for new user: {}", e);
                }
                // --- End: Update Aggregate Stats for USER ---
                break model
            },
            Err(DbErr::RecordNotInserted) => {
                retries += 1;
                continue;
            }
            Err(_) => {
                return HttpResponse::InternalServerError().finish();
            }
        };
    };

    let mut jar = CookieJar::new();
    let mut private_jar = jar.private_mut(&app_state.secret_key);

    let mut secure_cookie = Cookie::new("fit-session", user_model.id.to_string());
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

    let mut response = HttpResponse::Ok().json(serde_json::json!({ "status": "session_created" }));
    for cookie in jar.iter() {
        response.add_cookie(cookie).unwrap();
    }

    response
}

#[post("/api/auth/logout")]
pub async fn logout(app_state: web::Data<AppState>) -> impl Responder {
    let mut jar = CookieJar::new();
    let mut private_jar = jar.private_mut(&app_state.secret_key);

    // Expire the secure session cookie
    let mut secure_cookie = Cookie::new("fit-session", "");
    secure_cookie.set_path("/");
    secure_cookie.set_http_only(true);
    secure_cookie.set_same_site(SameSite::Lax);
    secure_cookie.set_expires(time::OffsetDateTime::now_utc() - Duration::days(1)); // Expire immediately
    private_jar.add(secure_cookie);

    // Expire the public session present cookie
    let mut public_cookie = Cookie::new("fit-session-present", "");
    public_cookie.set_path("/");
    public_cookie.set_same_site(SameSite::Lax);
    public_cookie.set_expires(time::OffsetDateTime::now_utc() - Duration::days(1)); // Expire immediately
    jar.add_original(public_cookie);

    let mut response = HttpResponse::SeeOther()
        .insert_header(("Location", "/")) // Redirect to home page
        .finish();

    for cookie in jar.iter() {
        response.add_cookie(cookie).unwrap();
    }

    response
}
