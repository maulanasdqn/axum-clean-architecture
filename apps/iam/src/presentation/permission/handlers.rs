use crate::application::permission::use_cases::{
    create::CreatePermissionUseCase,
    delete::{DeletePermissionCommand, DeletePermissionUseCase},
    detail::{PermissionDetailQuery, PermissionDetailUseCase},
    list::ListPermissionsUseCase,
    update::UpdatePermissionUseCase,
};
use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::AuthenticatedUser;
use crate::presentation::permission::dto::{
    CreatePermissionRequest, PermissionResponse, UpdatePermissionRequest,
};
use crate::presentation::state::AppState;
use axum::Extension;
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use paginator_axum::{PaginatedJson, PaginationQuery};
use paginator_rs::PaginatorResponse;
use tracing::instrument;
use uuid::Uuid;

#[instrument(skip_all, fields(actor = %actor.id))]
pub async fn list(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    PaginationQuery(params): PaginationQuery,
) -> Result<PaginatedJson<PermissionResponse>, AppError> {
    let use_case = ListPermissionsUseCase::new(state.permission_repository.clone());
    let page = use_case.execute(params).await?;
    let mapped = PaginatorResponse {
        data: page.data.into_iter().map(PermissionResponse::from).collect(),
        meta: page.meta,
    };
    Ok(PaginatedJson::from_response(mapped))
}

#[instrument(skip_all, fields(actor = %actor.id))]
pub async fn create(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Json(req): Json<CreatePermissionRequest>,
) -> Result<(StatusCode, Json<PermissionResponse>), AppError> {
    let use_case = CreatePermissionUseCase::new(state.permission_repository.clone());
    let permission = use_case.execute(req.into()).await?;
    Ok((StatusCode::CREATED, Json(permission.into())))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn detail(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<PermissionResponse>, AppError> {
    let use_case = PermissionDetailUseCase::new(state.permission_repository.clone());
    let permission = use_case.execute(PermissionDetailQuery { id }).await?;
    Ok(Json(permission.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn update(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePermissionRequest>,
) -> Result<Json<PermissionResponse>, AppError> {
    let use_case = UpdatePermissionUseCase::new(state.permission_repository.clone());
    let permission = use_case.execute(req.into_command(id)).await?;
    Ok(Json(permission.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn delete(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let use_case = DeletePermissionUseCase::new(state.permission_repository.clone());
    use_case.execute(DeletePermissionCommand { id }).await?;
    Ok(StatusCode::NO_CONTENT)
}
