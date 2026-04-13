use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct AssignRoleCommand {
    pub user_id: Uuid,
    pub role_id: Uuid,
}

pub struct AssignRoleToUserUseCase<R> {
    role_repository: R,
}

impl<R> AssignRoleToUserUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: AssignRoleCommand) -> Result<(), RepositoryError> {
        self.role_repository
            .assign_to_user(cmd.user_id, cmd.role_id)
            .await?;
        info!(user_id = %cmd.user_id, role_id = %cmd.role_id, "role assigned to user");
        Ok(())
    }
}
