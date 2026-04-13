use crate::domain::role::entity::{NewRole, Role, RolePatch};
use crate::domain::user::repository::RepositoryError;
use paginator_rs::{PaginationParams, PaginatorResponse};
use std::future::Future;
use uuid::Uuid;

pub trait RoleRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<Role>, RepositoryError>> + Send;

    fn find_by_name(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Option<Role>, RepositoryError>> + Send;

    fn create(
        &self,
        role: NewRole,
    ) -> impl Future<Output = Result<Role, RepositoryError>> + Send;

    fn update(
        &self,
        id: Uuid,
        patch: RolePatch,
    ) -> impl Future<Output = Result<Role, RepositoryError>> + Send;

    fn delete(&self, id: Uuid) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn list(
        &self,
        params: &PaginationParams,
    ) -> impl Future<Output = Result<PaginatorResponse<Role>, RepositoryError>> + Send;

    fn assign_to_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn remove_from_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn list_for_user(
        &self,
        user_id: Uuid,
    ) -> impl Future<Output = Result<Vec<Role>, RepositoryError>> + Send;

    fn attach_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn detach_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
