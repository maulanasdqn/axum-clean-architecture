use crate::domain::role::entity::Role;
use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use paginator_rs::{PaginationParams, PaginatorResponse};

pub struct ListRolesUseCase<R> {
    role_repository: R,
}

impl<R> ListRolesUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(
        &self,
        params: PaginationParams,
    ) -> Result<PaginatorResponse<Role>, RepositoryError> {
        self.role_repository.list(&params).await
    }
}
