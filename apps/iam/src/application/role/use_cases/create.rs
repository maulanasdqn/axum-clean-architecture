use crate::domain::role::entity::{NewRole, Role};
use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use tracing::info;
use uuid::Uuid;

pub struct CreateRoleCommand {
    pub name: String,
    pub description: Option<String>,
}

pub struct CreateRoleUseCase<R> {
    role_repository: R,
}

impl<R> CreateRoleUseCase<R>
where
    R: RoleRepository,
{
    pub fn new(role_repository: R) -> Self {
        Self { role_repository }
    }

    pub async fn execute(&self, cmd: CreateRoleCommand) -> Result<Role, RepositoryError> {
        let id = Uuid::new_v4();
        let role = self
            .role_repository
            .create(NewRole {
                id,
                name: cmd.name,
                description: cmd.description,
            })
            .await?;
        info!(role_id = %role.id, "role created");
        Ok(role)
    }
}
