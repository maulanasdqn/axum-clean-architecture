use crate::domain::permission::entity::Permission;
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use uuid::Uuid;

pub struct PermissionsForUserQuery {
    pub user_id: Uuid,
}

pub struct PermissionsForUserUseCase<P> {
    permission_repository: P,
}

impl<P> PermissionsForUserUseCase<P>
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
        query: PermissionsForUserQuery,
    ) -> Result<Vec<Permission>, RepositoryError> {
        self.permission_repository
            .find_for_user(query.user_id)
            .await
    }
}
