use crate::AppState;
use crate::entities::files;
use crate::entities::stat_events;
use actix_web::{HttpRequest, HttpResponse, Result, web};
use chrono::{Duration, Utc};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct ViewsCounterRequest {
    pub dir_uuid: String,
}

#[derive(Serialize)]
pub struct ViewsCounterResponse {
    pub success: bool,
    pub incremented: bool, // Indicates if the view count was actually incremented
}

// Endpoint to increment view counter with IP + directory rate limiting
pub async fn increment_view_count(
    req: web::Json<ViewsCounterRequest>,
    data: web::Data<AppState>,
    http_req: HttpRequest,
) -> Result<HttpResponse> {
    // Get client IP address
    let client_ip = get_client_ip(&http_req);

    // Create a unique key combining IP and directory UUID
    let cache_key = format!("{}_{}", client_ip, req.dir_uuid);

    // Clean up expired entries and check if this IP + directory combination has viewed in the last 5 minutes
    //
    // move this cleanup later, after cache check, to reduce unnecessary load and potentially useless operation
    //
    let mut should_increment = true;
    {
        let mut cache = data.ip_view_cache.lock().unwrap();

        // First, clean up expired entries
        let five_minutes_ago = Utc::now() - Duration::minutes(5);
        cache.retain(|_, &mut last_view_time| last_view_time > five_minutes_ago);

        // Then check if this IP + directory combination has viewed in the last 5 minutes
        if let Some(last_view_time) = cache.get(&cache_key) {
            let five_minutes_ago = Utc::now() - Duration::minutes(5);
            if *last_view_time > five_minutes_ago {
                // Rate limit: don't increment view count
                should_increment = false;
            }
        }
    }

    if !should_increment {
        // Rate limit: return success but indicate no increment happened
        return Ok(HttpResponse::Ok().json(ViewsCounterResponse {
            success: true,
            incremented: false,
        }));
    }

    // Update the cache with the current time for this IP + directory combination
    {
        let mut cache = data.ip_view_cache.lock().unwrap();
        // Clean up expired entries again before inserting
        let five_minutes_ago = Utc::now() - Duration::minutes(5);
        cache.retain(|_, &mut last_view_time| last_view_time > five_minutes_ago);

        // Insert the current IP + directory combination and time
        cache.insert(cache_key, Utc::now());
    }

    // Get database connection
    let db_connection = &data.conn;

    // Find the file record by dir_uuid
    let file_result = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(req.dir_uuid.parse::<Uuid>().unwrap()))
        .one(db_connection)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    if let Some(mut file_model) = file_result {
        // Increment the view count in the files table
        file_model.views += 1;

        // Update the database
        let update_model = files::ActiveModel {
            id: Set(file_model.id),
            views: Set(file_model.views),
            ..Default::default() // Only update the views column
        };

        update_model
            .update(db_connection)
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;

        // Add a VIEW stat event
        let stat_event = stat_events::ActiveModel {
            id: Set(Uuid::new_v4()),
            event_type: Set("VIEW".to_string()),
            timestamp: Set(Utc::now().into()),
            value_changed: Set(Some(1)), // Increment by 1
        };

        stat_event
            .insert(db_connection)
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;

        // Also increment the total views in aggregate_stats
        use crate::entities::aggregate_stats;
        let aggregate_stats_result = aggregate_stats::Entity::find_by_id(1)
            .one(db_connection)
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;

        if let Some(mut agg_stats) = aggregate_stats_result {
            // Increment the total views
            agg_stats.total_views += 1;

            // Update the aggregate stats
            let update_agg_model = aggregate_stats::ActiveModel {
                id: Set(agg_stats.id),
                total_views: Set(agg_stats.total_views),
                updated_at: Set(Utc::now().into()),
                ..Default::default() // Only update the total_views and updated_at columns
            };

            update_agg_model
                .update(db_connection)
                .await
                .map_err(actix_web::error::ErrorInternalServerError)?;
        }
    }

    Ok(HttpResponse::Ok().json(ViewsCounterResponse {
        success: true,
        incremented: true,
    }))
}

// Helper function to get client IP from request
fn get_client_ip(req: &HttpRequest) -> String {
    // Try to get IP from X-Forwarded-For header first (for when behind proxy/load balancer)
    if let Some(forwarded) = req.headers().get("X-Forwarded-For")
        && let Ok(forwarded_str) = forwarded.to_str()
    {
        // Take the first IP in the list (the original client IP)
        if let Some(ip) = forwarded_str.split(',').next() {
            return ip.trim().to_string();
        }
    }

    // Fallback to peer_addr if available
    if let Some(peer_addr) = req.peer_addr() {
        return peer_addr.ip().to_string();
    }

    // Default fallback
    "unknown".to_string()
}
