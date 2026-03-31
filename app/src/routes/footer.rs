use actix_web::{Error, HttpResponse, get, web};
use askama::Template;

use crate::AppState;

#[derive(Template)]
#[template(path = "terms.html")]
struct TermsTemplate;

#[derive(Template)]
#[template(path = "contact.html")]
struct ContactTemplate;

#[get("/tos")]
pub async fn terms_of_service(data: web::Data<AppState>) -> Result<HttpResponse, Error> {
    let _conn = &data.conn; // Example of how to access AppState if needed

    let html = TermsTemplate.render().expect("Failed to render terms.html");

    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}

#[get("/contact")]
pub async fn contact_form(data: web::Data<AppState>) -> Result<HttpResponse, Error> {
    let _conn = &data.conn; // Example of how to access AppState if needed

    let html = ContactTemplate
        .render()
        .expect("Failed to render contact.html");

    Ok(HttpResponse::Ok().content_type("text/html").body(html))
}
