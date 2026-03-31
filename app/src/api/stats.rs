use actix_web::{get, web, HttpResponse};
use serde::Serialize;
use sea_orm::{EntityTrait, ColumnTrait, QueryFilter};
use crate::entities::{aggregate_stats, stat_events};
use crate::AppState;
use chrono::{Utc, Duration};

// Constants for StatEvent types
const EVENT_TYPE_DIRECTORY: &str = "DIRECTORY";
const EVENT_TYPE_FILE: &str = "FILE";
const EVENT_TYPE_STORAGE: &str = "STORAGE";
const EVENT_TYPE_USER: &str = "USER";
const EVENT_TYPE_USER_REGISTERED: &str = "USER_REGISTERED";
const EVENT_TYPE_VIEW: &str = "VIEW";

#[derive(Serialize)]
pub struct StatsResponse {
    total: TotalStats,
    daily_change: DailyChangeStats,
}

#[derive(Serialize)]
pub struct TotalStats {
    directories: String,
    files: String,
    storage_used: String,
    users: String,
    registered_users: String, // Add this
    views: String,
}

#[derive(Serialize)]
pub struct DailyChangeStats {
    directories: String,
    files: String,
    storage_used: String,
    users: String,
    registered_users: String, // Add this
    views: String,
}

#[get("/stats")]
pub async fn get_stats(data: web::Data<AppState>) -> Result<HttpResponse, actix_web::Error> {
    let db_connection = &data.conn;

    let total_stats_db = aggregate_stats::Entity::find_by_id(1)
        .one(db_connection)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?
        .ok_or_else(|| actix_web::error::ErrorNotFound("Aggregate stats not found"))?;

    let total_stats = TotalStats {
        directories: total_stats_db.total_directories.to_string(),
        files: total_stats_db.total_files_uploaded.to_string(),
        storage_used: format_bytes(total_stats_db.total_storage_used as u64),
        users: total_stats_db.total_users.to_string(),
        registered_users: total_stats_db.users_registered.to_string(),
        views: total_stats_db.total_views.to_string(),
    };

    let twenty_four_hours_ago = Utc::now().checked_sub_signed(Duration::hours(24)).unwrap_or_else(Utc::now);

    let stat_events_last_24h = stat_events::Entity::find()
        .filter(stat_events::Column::Timestamp.gte(twenty_four_hours_ago))
        .all(db_connection)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    let mut daily_directories_change: i64 = 0;
    let mut daily_files_change: i64 = 0;
    let mut daily_storage_change: i64 = 0;
    let mut daily_users_change: i64 = 0;
    let mut daily_registered_users_change: i64 = 0; // Add this
    let mut daily_views_change: i64 = 0;

    for event in stat_events_last_24h {
        match event.event_type.as_str() {
            EVENT_TYPE_DIRECTORY => daily_directories_change += event.value_changed.unwrap_or(0),
            EVENT_TYPE_FILE => daily_files_change += event.value_changed.unwrap_or(0),
            EVENT_TYPE_STORAGE => daily_storage_change += event.value_changed.unwrap_or(0),
            EVENT_TYPE_USER => daily_users_change += event.value_changed.unwrap_or(0),
            EVENT_TYPE_USER_REGISTERED => daily_registered_users_change += event.value_changed.unwrap_or(0),
            EVENT_TYPE_VIEW => daily_views_change += event.value_changed.unwrap_or(0),
            _ => { /* Ignore unknown event types */ }
        }
    }

    let daily_change_stats = DailyChangeStats {
        directories: format!("{:+}", daily_directories_change),
        files: format!("{:+}", daily_files_change),
        storage_used: {
            let formatted_bytes = format_bytes(daily_storage_change.unsigned_abs() as u64);
            if daily_storage_change >= 0 {
                format!("+{}", formatted_bytes)
            } else {
                format!("-{}", formatted_bytes)
            }
        },
        users: format!("{:+}", daily_users_change),
        registered_users: format!("{:+}", daily_registered_users_change),
        views: format!("{:+}", daily_views_change),
    };

    let response = StatsResponse {
        total: total_stats,
        daily_change: daily_change_stats,
    };

    Ok(HttpResponse::Ok().json(response))
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes < KB {
        format!("{} B", bytes)
    } else if bytes < MB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else if bytes < GB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes < TB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else {
        format!("{:.1} TB", bytes as f64 / TB as f64)
    }
}

pub fn stats_config(cfg: &mut web::ServiceConfig) {
    cfg.service(get_stats);
}