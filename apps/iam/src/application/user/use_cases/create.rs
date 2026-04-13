use crate::application::auth::ports::password::PasswordService;
use crate::domain::auth::errors::AuthError;
use crate::domain::user::entity::{NewUser, User};
use crate::domain::user::repository::{RepositoryError, UserRepository};
use tracing::info;
use uuid::Uuid;

pub struct CreateUserCommand {
    pub email: String,
    pub password: String,
}

pub struct CreateUserUseCase<P, R> {
    password_service: P,
    user_repository: R,
}

impl<P, R> CreateUserUseCase<P, R>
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

    pub async fn execute(&self, cmd: CreateUserCommand) -> Result<User, AuthError> {
        if self
            .user_repository
            .find_by_email(&cmd.email)
            .await
            .map_err(|e| AuthError::RepositoryError(e.to_string()))?
            .is_some()
        {
            return Err(AuthError::EmailAlreadyExists);
        }

        let password_hash = self
            .password_service
            .hash(&cmd.password)
            .await
            .map_err(|e| AuthError::PasswordHashFailed(e.to_string()))?;

        let id = Uuid::new_v4();
        let user = self
            .user_repository
            .create(NewUser {
                id,
                email: cmd.email,
                password_hash,
            })
            .await
            .map_err(|e| match e {
                RepositoryError::Conflict(_) => AuthError::EmailAlreadyExists,
                other => AuthError::RepositoryError(other.to_string()),
            })?;

        info!(user_id = %user.id, "user created");
        Ok(user)
    }
}
