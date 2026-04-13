use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct RemoveRoleCommand {
    pub user_id: Uuid,
    pub role_id: Uuid,
}

pub struct RemoveRoleFromUserUseCase<R> {
    role_repository: R,
}

impl<R> RemoveRoleFromUserUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: RemoveRoleCommand) -> Result<(), RepositoryError> {
        self.role_repository
            .remove_from_user(cmd.user_id, cmd.role_id)
            .await?;
        info!(user_id = %cmd.user_id, role_id = %cmd.role_id, "role removed from user");
        Ok(())
    }
}
