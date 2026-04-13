pub mod dto;
pub mod handlers;

use axum::Router;
use axum::routing::post;

pub fn router() -> Router {
    Router::new()
        .route("/login", post(handlers::login))
        .route("/register", post(handlers::register))
}
