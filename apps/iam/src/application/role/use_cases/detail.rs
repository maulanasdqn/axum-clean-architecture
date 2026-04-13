use crate::domain::role::entity::Role;
use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use uuid::Uuid;

pub struct RoleDetailQuery {
    pub id: Uuid,
}

pub struct RoleDetailUseCase<R> {
    role_repository: R,
}

impl<R> RoleDetailUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, query: RoleDetailQuery) -> Result<Role, RepositoryError> {
        self.role_repository
            .find_by_id(query.id)
            .await?
            .ok_or(RepositoryError::NotFound)
    }
}
