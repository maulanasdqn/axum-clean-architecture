use crate::domain::permission::entity::{Permission, PermissionPatch};
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct UpdatePermissionCommand {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}

pub struct UpdatePermissionUseCase<P> {
    permission_repository: P,
}

impl<P> UpdatePermissionUseCase<P>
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
        cmd: UpdatePermissionCommand,
    ) -> Result<Permission, RepositoryError> {
        let permission = self
            .permission_repository
            .update(
                cmd.id,
                PermissionPatch {
                    name: cmd.name,
                    description: cmd.description,
                },
            )
            .await?;
        info!(permission_id = %permission.id, "permission updated");
        Ok(permission)
    }
}
