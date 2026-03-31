use actix_web::middleware::Logger;
use actix_web::{App, Error, HttpResponse, HttpServer, get, web};
use askama::Template;
use cookie::Key;
use dotenvy::dotenv;
use env_logger::Env;
use sea_orm::{Database, DatabaseConnection};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::env;
use chrono::{DateTime, Utc};

mod api;
mod entities;
mod routes;
// use crate::routes::footer;

#[derive(Template)]
#[template(path = "index.html")]
struct Index;

#[derive(Clone)]
struct AppState {
    conn: DatabaseConnection,
    secret_key: Key,
    ip_view_cache: Arc<Mutex<HashMap<String, DateTime<Utc>>>>,
}

#[get("/")]
async fn home(data: web::Data<AppState>) -> Result<HttpResponse, Error> {
    let _conn = &data.conn;

    let html = Index.render().expect("err");

    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

#[actix_web::main]
async fn start() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(Env::default().default_filter_or("debug"));

    let db_url = env::var("DATABASE_URL").unwrap();
    let conn = Database::connect(&db_url).await.unwrap();

    let secret_key_hex = env::var("APP_SECRET_KEY").expect("APP_SECRET_KEY must be set in .env");

    let secret_key_bytes =
        hex::decode(secret_key_hex).expect("APP_SECRET_KEY must be a valid hex string");

    let secret_key = Key::from(&secret_key_bytes);

    let state = AppState { 
        conn, 
        secret_key,
        ip_view_cache: Arc::new(Mutex::new(HashMap::new())),
    };

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .app_data(state.secret_key.clone()) // Add secret key to app data for PrivateCookieJar
            .wrap(Logger::default())
            .configure(init)
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}

fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(home);

    cfg.service(web::resource("/api/upload").route(web::post().to(api::upload_multipart::upload)));

    cfg.service(routes::view::view_item);
    cfg.service(routes::view::view_item_short_url);

    cfg.service(api::viewer::get_files_list);
    cfg.service(api::viewer::batch_presign_urls);

    cfg.service(api::auth::create_anonymous_session);
    cfg.service(api::auth::logout);
    cfg.service(api::register_login::claim_account);
    cfg.service(api::register_login::login);
    cfg.service(routes::account::account_page);
    cfg.service(api::user::get_uploaded_items);

    // User settings routes
    cfg.service(
        web::scope("/api/user")
            .route("/change-username", web::post().to(api::user_settings::change_username))
            .route("/change-password", web::post().to(api::user_settings::change_password))
    );

    cfg.service(api::settings::toggle_visibility);
    cfg.service(api::settings::toggle_short_url);
    cfg.service(api::settings::delete_item);
    cfg.service(
        web::resource("/api/report_abuse").route(web::post().to(api::report::report_abuse)),
    );
    cfg.service(web::resource("/api/feedback").route(web::post().to(api::feedback::send_feedback)));
    cfg.service(web::resource("/api/views_counter").route(web::post().to(api::views_counter::increment_view_count)));
    api::stats::stats_config(cfg);

    cfg.service(routes::footer::terms_of_service);
    cfg.service(routes::footer::contact_form);
}

pub fn main() {
    let result = start();
    if let Some(err) = result.err() {
        println!("Error: {err}");
    }
}
