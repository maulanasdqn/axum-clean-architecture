use crate::domain::permission::entity::Permission;
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use paginator_rs::{PaginationParams, PaginatorResponse};

pub struct ListPermissionsUseCase<P> {
    permission_repository: P,
}

impl<P> ListPermissionsUseCase<P>
where
    P: PermissionRepository,
{
    pub fn new(permission_repository: P) -> Self {
        Self {
            permission_repository,
        }
    }

    pub async fn execute(
        &self,
        params: PaginationParams,
    ) -> Result<PaginatorResponse<Permission>, RepositoryError> {
        self.permission_repository.list(&params).await
    }
}
