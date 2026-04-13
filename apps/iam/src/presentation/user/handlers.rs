use crate::application::user::use_cases::{
    create::CreateUserUseCase,
    delete::{DeleteUserCommand, DeleteUserUseCase},
    detail::{UserDetailQuery, UserDetailUseCase},
    list::ListUsersUseCase,
    update::UpdateUserUseCase,
};
use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::AuthenticatedUser;
use crate::presentation::state::AppState;
use crate::presentation::user::dto::{CreateUserRequest, UpdateUserRequest, UserResponse};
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
) -> Result<PaginatedJson<UserResponse>, AppError> {
    let use_case = ListUsersUseCase::new(state.user_repository.clone());
    let page = use_case.execute(params).await?;
    let mapped = PaginatorResponse {
        data: page.data.into_iter().map(UserResponse::from).collect(),
        meta: page.meta,
    };
    Ok(PaginatedJson::from_response(mapped))
}

#[instrument(skip_all, fields(actor = %actor.id, email = %req.email))]
pub async fn create(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let use_case = CreateUserUseCase::new(
        state.password_service.clone(),
        state.user_repository.clone(),
    );
    let user = use_case.execute(req.into()).await?;
    Ok((StatusCode::CREATED, Json(user.into())))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn detail(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, AppError> {
    let use_case = UserDetailUseCase::new(state.user_repository.clone());
    let user = use_case.execute(UserDetailQuery { id }).await?;
    Ok(Json(user.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn update(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, AppError> {
    let use_case = UpdateUserUseCase::new(
        state.password_service.clone(),
        state.user_repository.clone(),
    );
    let user = use_case.execute(req.into_command(id)).await?;
    Ok(Json(user.into()))
}

#[instrument(skip_all, fields(actor = %actor.id, target = %id))]
pub async fn delete(
    Extension(state): Extension<AppState>,
    Extension(actor): Extension<AuthenticatedUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let use_case = DeleteUserUseCase::new(state.user_repository.clone());
    use_case.execute(DeleteUserCommand { id }).await?;
    Ok(StatusCode::NO_CONTENT)
}
