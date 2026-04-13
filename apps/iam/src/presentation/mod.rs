pub mod auth;
pub mod error;
pub mod me;
pub mod middleware;
pub mod permission;
pub mod role;
pub mod state;
pub mod user;

use axum::{Extension, Router};
use state::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .nest("/auth", auth::router())
        .nest("/me", me::router())
        .nest("/users", user::router())
        .nest("/roles", role::router())
        .nest("/permissions", permission::router())
        .layer(Extension(state))
}
