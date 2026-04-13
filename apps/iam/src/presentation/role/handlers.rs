use crate::application::role::use_cases::{
    assign_to_user::{AssignRoleCommand, AssignRoleToUserUseCase},
    attach_permission::{AttachPermissionCommand, AttachPermissionUseCase},
    create::CreateRoleUseCase,
    delete::{DeleteRoleCommand, DeleteRoleUseCase},
    detach_permission::{DetachPermissionCommand, DetachPermissionUseCase},
    detail::{RoleDetailQuery, RoleDetailUseCase},
    list::ListRolesUseCase,
    remove_from_user::{RemoveRoleCommand, RemoveRoleFromUserUseCase},
    update::UpdateRoleUseCase,
};
use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::AuthenticatedUser;
use crate::presentation::role::dto::{CreateRoleRequest, RoleResponse, UpdateRoleRequest};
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
) -> Result<PaginatedJson<RoleResponse>, AppError> {
    let use_case = ListRolesUseCase::new(state.role_repository.clone());
    let page = use_case.execute(params).await?;
    let mapped = PaginatorResponse {
        data: page.data.into_iter().map(RoleResponse::from).collect(),
        meta: page.meta,
    };
    Ok(PaginatedJson::from_response(mapped))
}

#[instrument(skip_all, fields(actor = %actor.id))]
pub async fn create(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Json(req): Json<CreateRoleRequest>,
) -> Result<(StatusCode, Json<RoleResponse>), AppError> {
    let use_case = CreateRoleUseCase::new(state.role_repository.clone());
    let role = use_case.execute(req.into()).await?;
    Ok((StatusCode::CREATED, Json(role.into())))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn detail(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<RoleResponse>, AppError> {
    let use_case = RoleDetailUseCase::new(state.role_repository.clone());
    let role = use_case.execute(RoleDetailQuery { id }).await?;
    Ok(Json(role.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn update(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<RoleResponse>, AppError> {
    let use_case = UpdateRoleUseCase::new(state.role_repository.clone());
    let role = use_case.execute(req.into_command(id)).await?;
    Ok(Json(role.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn delete(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let use_case = DeleteRoleUseCase::new(state.role_repository.clone());
    use_case.execute(DeleteRoleCommand { id }).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[instrument(skip_all, fields(actor = %actor.id, role = %role_id, permission = %permission_id))]
pub async fn attach_permission(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let use_case = AttachPermissionUseCase::new(state.role_repository.clone());
    use_case
        .execute(AttachPermissionCommand {
            role_id,
            permission_id,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[instrument(skip_all, fields(actor = %actor.id, role = %role_id, permission = %permission_id))]
pub async fn detach_permission(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let use_case = DetachPermissionUseCase::new(state.role_repository.clone());
    use_case
        .execute(DetachPermissionCommand {
            role_id,
            permission_id,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[instrument(skip_all, fields(actor = %actor.id, target = %user_id, role = %role_id))]
pub async fn assign_to_user(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path((user_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let use_case = AssignRoleToUserUseCase::new(state.role_repository.clone());
    use_case
        .execute(AssignRoleCommand { user_id, role_id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[instrument(skip_all, fields(actor = %actor.id, target = %user_id, role = %role_id))]
pub async fn remove_from_user(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path((user_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let use_case = RemoveRoleFromUserUseCase::new(state.role_repository.clone());
    use_case
        .execute(RemoveRoleCommand { user_id, role_id })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
