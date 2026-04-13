use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct AttachPermissionCommand {
    pub role_id: Uuid,
    pub permission_id: Uuid,
}

pub struct AttachPermissionUseCase<R> {
    role_repository: R,
}

impl<R> AttachPermissionUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: AttachPermissionCommand) -> Result<(), RepositoryError> {
        self.role_repository
            .attach_permission(cmd.role_id, cmd.permission_id)
            .await?;
        info!(
            role_id = %cmd.role_id,
            permission_id = %cmd.permission_id,
            "permission attached to role"
        );
        Ok(())
    }
}
