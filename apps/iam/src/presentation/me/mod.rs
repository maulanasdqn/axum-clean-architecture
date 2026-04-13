pub mod handlers;

use crate::presentation::middleware::auth::require_auth;
use axum::Router;
use axum::middleware::from_fn;
use axum::routing::get;

pub fn router() -> Router {
    Router::new()
        .route("/permissions", get(handlers::permissions))
        .layer(from_fn(require_auth))
}
