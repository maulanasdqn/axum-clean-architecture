use crate::application::auth::ports::password::PasswordService;
use crate::domain::auth::errors::AuthError;
use crate::domain::user::entity::{User, UserPatch};
use crate::domain::user::repository::{RepositoryError, UserRepository};
use tracing::info;
use uuid::Uuid;

pub struct UpdateUserCommand {
    pub id: Uuid,
    pub email: Option<String>,
    pub password: Option<String>,
}

pub struct UpdateUserUseCase<P, R> {
    password_service: P,
    user_repository: R,
}

impl<P, R> UpdateUserUseCase<P, R>
where
    P: PasswordService,
    R: UserRepository,
{
    pub fn new(password_service: P, user_repository: R) -> Self {
        Self {
            password_service,
            user_repository,
        }
    }

    pub async fn execute(&self, cmd: UpdateUserCommand) -> Result<User, AuthError> {
        let password_hash = match cmd.password {
            Some(plain) => Some(
                self.password_service
                    .hash(&plain)
                    .await
                    .map_err(|e| AuthError::PasswordHashFailed(e.to_string()))?,
            ),
            None => None,
        };

        let patch = UserPatch {
            email: cmd.email,
            password_hash,
        };

        let user = self
            .user_repository
            .update(cmd.id, patch)
            .await
            .map_err(|e| match e {
                RepositoryError::NotFound => AuthError::UserNotFound,
                RepositoryError::Conflict(_) => AuthError::EmailAlreadyExists,
                other => AuthError::RepositoryError(other.to_string()),
            })?;

        info!(user_id = %user.id, "user updated");
        Ok(user)
    }
}
