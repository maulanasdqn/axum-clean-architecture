use crate::domain::role::entity::{Role, RolePatch};
use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct UpdateRoleCommand {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}

pub struct UpdateRoleUseCase<R> {
    role_repository: R,
}

impl<R> UpdateRoleUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: UpdateRoleCommand) -> Result<Role, RepositoryError> {
        let role = self
            .role_repository
            .update(
                cmd.id,
                RolePatch {
                    name: cmd.name,
                    description: cmd.description,
                },
            )
            .await?;
        info!(role_id = %role.id, "role updated");
        Ok(role)
    }
}
