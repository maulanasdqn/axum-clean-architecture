use crate::domain::auth::errors::AuthError;
use crate::domain::user::repository::{RepositoryError, UserRepository};
use tracing::info;
use uuid::Uuid;

pub struct DeleteUserCommand {
    pub id: Uuid,
}

pub struct DeleteUserUseCase<R> {
    user_repository: R,
}

impl<R> DeleteUserUseCase<R>
where
    R: UserRepository,
{
    pub fn new(user_repository: R) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, cmd: DeleteUserCommand) -> Result<(), AuthError> {
        self.user_repository
            .delete(cmd.id)
            .await
            .map_err(|e| match e {
                RepositoryError::NotFound => AuthError::UserNotFound,
                other => AuthError::RepositoryError(other.to_string()),
            })?;
        info!(user_id = %cmd.id, "user deleted");
        Ok(())
    }
}
