use percent_encoding::percent_decode_str;
use crate::AppState;
use crate::entities::files;
use actix_web::{Error, HttpResponse, get, post, web};
use futures_util::stream::{self, StreamExt};
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::error::S3Error;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use std::env;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PresignRequest {
    pub paths: Vec<String>,
}

#[derive(Serialize)]
pub struct PresignResponse {
    pub urls: Vec<String>,
}

#[derive(Serialize)]
pub struct FileDetailResponse {
    pub name: String,
    pub size: u64,
    pub file_type: String,
    pub formatted_size: String,
}

fn get_file_type(filename: &str) -> &str {
    let extension = filename.split('.').last().unwrap_or("").to_lowercase();
    match extension.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" => "image",
        "mp4" | "webm" | "ogg" => "video",
        "mp3" | "wav" | "flac" => "audio",
        _ => "other",
    }
}

fn format_size(size_bytes: u64) -> String {
    if size_bytes == 0 {
        return "0 B".to_string();
    }
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let size = size_bytes as f64;

    if size < KIB {
        format!("{} B", size)
    } else if size < MIB {
        format!("{:.1} KB", size / KIB)
    } else if size < GIB {
        format!("{:.1} MB", size / MIB)
    } else {
        format!("{:.1} GB", size / GIB)
    }
}

async fn get_s3_bucket() -> Result<Box<Bucket>, S3Error> {
    let access_key = env::var("S3_ACCESS_KEY");
    let secret_key = env::var("S3_SECRET_KEY");

    let credentials = if let (Ok(access), Ok(secret)) = (access_key, secret_key) {
        Credentials::new(Some(&access), Some(&secret), None, None, None).unwrap()
    } else {
        println!(
            "WARNING: S3 credentials not found in environment variables. Using hardcoded credentials for local development."
        );
        Credentials::new(
            Some("K08QNF0VZWDQJ2TSFUXW"),
            Some("67zcfTLfen9BJ3xT5BI9Eveh0U4HJ2A0mKdDxzdb"),
            None,
            None,
            None,
        )
        .unwrap()
    };

    let bucket_name = env::var("S3_BUCKET").unwrap();
    let region = env::var("S3_REGION").unwrap().parse().unwrap();

    Bucket::new(&bucket_name, region, credentials)
}

#[get("/api/files/{dir_uuid}")]
pub async fn get_files_list(
    data: web::Data<AppState>,
    dir_uuid: web::Path<Uuid>,
) -> Result<HttpResponse, Error> {
    let conn = &data.conn;
    let dir_uuid_val = dir_uuid.into_inner();

    if let Some(file_model) = files::Entity::find()
        .filter(files::Column::DirUuid4.eq(dir_uuid_val))
        .one(conn)
        .await
        .unwrap()
    {
        let files_json = file_model.files.unwrap_or_else(|| serde_json::json!([]));
        let files_list: Vec<files::FileDetail> =
            serde_json::from_value(files_json).unwrap_or_default();

        let response: Vec<FileDetailResponse> = files_list
            .into_iter()
            .map(|file| FileDetailResponse {
                name: file.name.clone(),
                size: file.size,
                file_type: get_file_type(&file.name).to_string(),
                formatted_size: format_size(file.size),
            })
            .collect();

        Ok(HttpResponse::Ok().json(response))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}

#[post("/api/batch-presign")]
pub async fn batch_presign_urls(
    _data: web::Data<AppState>,
    files_to_presign: web::Json<PresignRequest>,
) -> Result<HttpResponse, Error> {
    let bucket = Arc::new(get_s3_bucket().await.unwrap());

    let urls: Vec<String> = stream::iter(files_to_presign.paths.clone())
        .map(|path| {
            let bucket = bucket.clone();
            async move { 
                let decoded_path = percent_decode_str(&path)
                    .decode_utf8()
                    .expect("Failed to decode URL percent encoding");
                bucket.presign_get(&decoded_path, 3600, None).await.unwrap() 
            }
        })
        .buffer_unordered(20)
        .collect::<Vec<_>>()
        .await;

    Ok(HttpResponse::Ok().json(PresignResponse { urls }))
}
