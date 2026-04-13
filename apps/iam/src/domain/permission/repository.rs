use crate::domain::permission::entity::{NewPermission, Permission, PermissionPatch};
use crate::domain::user::repository::RepositoryError;
use paginator_rs::{PaginationParams, PaginatorResponse};
use std::future::Future;
use uuid::Uuid;

pub trait PermissionRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<Permission>, RepositoryError>> + Send;

    fn find_by_name(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Option<Permission>, RepositoryError>> + Send;

    fn create(
        &self,
        permission: NewPermission,
    ) -> impl Future<Output = Result<Permission, RepositoryError>> + Send;

    fn update(
        &self,
        id: Uuid,
        patch: PermissionPatch,
    ) -> impl Future<Output = Result<Permission, RepositoryError>> + Send;

    fn delete(&self, id: Uuid) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn list(
        &self,
        params: &PaginationParams,
    ) -> impl Future<Output = Result<PaginatorResponse<Permission>, RepositoryError>> + Send;

    fn find_for_user(
        &self,
        user_id: Uuid,
    ) -> impl Future<Output = Result<Vec<Permission>, RepositoryError>> + Send;
}
