use crate::application::permission::use_cases::for_user::{
    PermissionsForUserQuery, PermissionsForUserUseCase,
};
use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::AuthenticatedUser;
use crate::presentation::permission::dto::PermissionResponse;
use crate::presentation::state::AppState;
use axum::Extension;
use axum::Json;
use tracing::instrument;

#[instrument(skip_all, fields(actor = %actor.id))]
pub async fn permissions(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<PermissionResponse>>, AppError> {
    let use_case = PermissionsForUserUseCase::new(state.permission_repository.clone());
    let perms = use_case
        .execute(PermissionsForUserQuery { user_id: actor.id })
        .await?;
    Ok(Json(perms.into_iter().map(PermissionResponse::from).collect()))
}
