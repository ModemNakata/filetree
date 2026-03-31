use actix_web::{HttpResponse, Responder, web};
use reqwest;
use serde::Deserialize;
use serde_json::json;
use std::env;

#[derive(Deserialize)]
pub struct FeedbackPayload {
    message: String,
    feedback_type: String,
}

pub async fn send_feedback(payload: web::Json<FeedbackPayload>) -> impl Responder {
    if payload.message.trim().is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "Message cannot be empty"
        }));
    }

    if payload.feedback_type.trim().is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "Feedback type is required"
        }));
    }

    let bot_token = match env::var("TELEGRAM_BOT_TOKEN") {
        Ok(token) => token,
        Err(_) => {
            return HttpResponse::InternalServerError().json(json!({
                "error": "Telegram bot not configured"
            }));
        }
    };

    let chat_id = match env::var("TELEGRAM_CHAT_ID") {
        Ok(id) => id,
        Err(_) => {
            return HttpResponse::InternalServerError().json(json!({
                "error": "Telegram chat not configured"
            }));
        }
    };

    let message = format!(
        "📬 New Feedback\n\n\
         <b>Type:</b> {}\n\
         <b>Message:</b>\n{}\n\n\
         ",
        payload.feedback_type, payload.message
    );

    let client = reqwest::Client::new();

    let res = client
        .post(format!(
            "https://api.telegram.org/bot{}/sendMessage",
            bot_token
        ))
        .json(&json!({
            "chat_id": chat_id,
            "text": message,
            "parse_mode": "HTML",
        }))
        .send()
        .await;

    match res {
        Ok(response) => {
            if response.status().is_success() {
                HttpResponse::Ok().json(json!({
                    "success": true,
                    "message": "Feedback sent successfully"
                }))
            } else {
                HttpResponse::InternalServerError().json(json!({
                    "error": "Failed to send feedback"
                }))
            }
        }
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Failed to send feedback"
        })),
    }
}
