use actix_web::{HttpResponse, Responder, web};
use reqwest;
use serde::Deserialize;
use serde_json::json;
use std::env;

#[derive(Deserialize)]
pub struct ReportAbusePayload {
    dir_uuid: String,
}

pub async fn report_abuse(payload: web::Json<ReportAbusePayload>) -> impl Responder {
    let bot_token = env::var("TELEGRAM_BOT_TOKEN").expect("TELEGRAM_BOT_TOKEN not set");
    let chat_id = env::var("TELEGRAM_CHAT_ID").expect("TELEGRAM_CHAT_ID not set");

    let client = reqwest::Client::new();
    let message = format!("Abuse report for directory: /view/{}", payload.dir_uuid);

    let res = client
        .post(format!(
            "https://api.telegram.org/bot{}/sendMessage",
            bot_token
        ))
        .json(&json!({
            "chat_id": chat_id,
            "text": message,
        }))
        .send()
        .await;

    match res {
        Ok(response) => {
            if response.status().is_success() {
                HttpResponse::Ok().finish()
            } else {
                HttpResponse::InternalServerError().finish()
            }
        }
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
