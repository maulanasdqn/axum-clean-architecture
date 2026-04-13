use crate::domain::permission::entity::{NewPermission, Permission};
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct CreatePermissionCommand {
    pub name: String,
    pub description: Option<String>,
}

pub struct CreatePermissionUseCase<P> {
    permission_repository: P,
}

impl<P> CreatePermissionUseCase<P>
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
        cmd: CreatePermissionCommand,
    ) -> Result<Permission, RepositoryError> {
        let id = Uuid::new_v4();
        let permission = self
            .permission_repository
            .create(NewPermission {
                id,
                name: cmd.name,
                description: cmd.description,
            })
            .await?;
        info!(permission_id = %permission.id, "permission created");
        Ok(permission)
    }
}
