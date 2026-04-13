pub mod dto;
pub mod handlers;

use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::{AuthenticatedUser, require_auth};
use crate::presentation::middleware::permission::ensure_permission;
use crate::presentation::state::AppState;
use axum::Extension;
use axum::Router;
use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::routing::{get, post};

pub fn router() -> Router {
    Router::new()
        .route("/", get(handlers::list).post(handlers::create))
        .route(
            "/{id}",
            get(handlers::detail)
                .patch(handlers::update)
                .delete(handlers::delete),
        )
        .route(
            "/{role_id}/permissions/{permission_id}",
            post(handlers::attach_permission).delete(handlers::detach_permission),
        )
        .layer(from_fn(
            |Extension(state): Extension<AppState>,
             Extension(actor): Extension<AuthenticatedUser>,
             req: Request,
             next: Next| async move {
                ensure_permission(&state, &actor, "rbac:manage").await?;
                Ok::<Response, AppError>(next.run(req).await)
            },
        ))
        .layer(from_fn(require_auth))
}
