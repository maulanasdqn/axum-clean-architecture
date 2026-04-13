use crate::application::auth::use_cases::login::LoginUseCase;
use crate::application::auth::use_cases::register::RegisterUseCase;
use crate::presentation::auth::dto::{
    AuthLoginRequest, AuthLoginResponse, AuthRegisterRequest,
};
use crate::presentation::error::AppError;
use crate::presentation::state::AppState;
use axum::Extension;
use axum::Json;
use axum::http::StatusCode;
use tracing::instrument;

#[instrument(skip_all, fields(email = %req.email))]
pub async fn login(
    Extension(state): Extension<AppState>,
    Json(req): Json<AuthLoginRequest>,
) -> Result<Json<AuthLoginResponse>, AppError> {
    let use_case = LoginUseCase::new(
        state.password_service.clone(),
        state.token_service.clone(),
        state.user_repository.clone(),
    );
    let tokens = use_case.execute(req.into()).await?;
    Ok(Json(tokens.into()))
}

#[instrument(skip_all, fields(email = %req.email))]
pub async fn register(
    Extension(state): Extension<AppState>,
    Json(req): Json<AuthRegisterRequest>,
) -> Result<(StatusCode, Json<AuthLoginResponse>), AppError> {
    let use_case = RegisterUseCase::new(
        state.password_service.clone(),
        state.token_service.clone(),
        state.user_repository.clone(),
    );
    let tokens = use_case.execute(req.into()).await?;
    Ok((StatusCode::CREATED, Json(tokens.into())))
}
