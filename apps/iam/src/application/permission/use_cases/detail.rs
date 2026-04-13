use crate::domain::permission::entity::Permission;
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use uuid::Uuid;

pub struct PermissionDetailQuery {
    pub id: Uuid,
}

pub struct PermissionDetailUseCase<P> {
    permission_repository: P,
}

impl<P> PermissionDetailUseCase<P>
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
        query: PermissionDetailQuery,
    ) -> Result<Permission, RepositoryError> {
        self.permission_repository
            .find_by_id(query.id)
            .await?
            .ok_or(RepositoryError::NotFound)
    }
}
