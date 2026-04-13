use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct DeletePermissionCommand {
    pub id: Uuid,
}

pub struct DeletePermissionUseCase<P> {
    permission_repository: P,
}

impl<P> DeletePermissionUseCase<P>
where
    P: PermissionRepository,
{
    pub fn new(permission_repository: P) -> Self {
        Self {
            permission_repository,
        }
    }

    pub async fn execute(&self, cmd: DeletePermissionCommand) -> Result<(), RepositoryError> {
        self.permission_repository.delete(cmd.id).await?;
        info!(permission_id = %cmd.id, "permission deleted");
        Ok(())
    }
}
