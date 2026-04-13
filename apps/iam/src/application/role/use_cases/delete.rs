use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct DeleteRoleCommand {
    pub id: Uuid,
}

pub struct DeleteRoleUseCase<R> {
    role_repository: R,
}

impl<R> DeleteRoleUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: DeleteRoleCommand) -> Result<(), RepositoryError> {
        self.role_repository.delete(cmd.id).await?;
        info!(role_id = %cmd.id, "role deleted");
        Ok(())
    }
}
