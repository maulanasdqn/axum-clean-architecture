use crate::application::auth::ports::token::TokenService;
use crate::presentation::error::AppError;
use crate::presentation::state::AppState;
use axum::extract::Extension;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use tracing::warn;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AuthenticatedUser {
    pub id: Uuid,
}

pub async fn require_auth(
    Extension(state): Extension<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            warn!("missing authorization header");
            AppError::Unauthorized
        })?;

    let token = header.strip_prefix("Bearer ").ok_or_else(|| {
        warn!("authorization header missing Bearer prefix");
        AppError::Unauthorized
    })?;

    let sub = state
        .token_service
        .verify_access_token(token)
        .map_err(AppError::from)?;

    let id = Uuid::parse_str(&sub).map_err(|_| {
        warn!(sub = %sub, "token sub is not a valid uuid");
        AppError::Unauthorized
    })?;

    req.extensions_mut().insert(AuthenticatedUser { id });
    Ok(next.run(req).await)
}
