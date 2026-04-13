use crate::application::auth::ports::password::PasswordService;
use crate::application::auth::ports::token::TokenService;
use crate::application::auth::use_cases::login::AuthTokens;
use crate::domain::auth::errors::AuthError;
use crate::domain::user::entity::NewUser;
use crate::domain::user::repository::{RepositoryError, UserRepository};
use tracing::info;
use uuid::Uuid;

pub struct RegisterCommand {
    pub email: String,
    pub password: String,
}

pub struct RegisterUseCase<P, T, R> {
    password_service: P,
    token_service: T,
    user_repository: R,
}

impl<P, T, R> RegisterUseCase<P, T, R>
where
    P: PasswordService,
    T: TokenService,
    R: UserRepository,
{
    pub fn new(password_service: P, token_service: T, user_repository: R) -> Self {
        Self {
            password_service,
            token_service,
            user_repository,
        }
    }

    pub async fn execute(&self, cmd: RegisterCommand) -> Result<AuthTokens, AuthError> {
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

        let (access_token, refresh_token) = self
            .token_service
            .generate_auth_tokens(&user.id.to_string())
            .await
            .map_err(|e| AuthError::TokenGenerationFailed(e.to_string()))?;

        info!(user_id = %user.id, "user registered");
        Ok(AuthTokens {
            access_token,
            refresh_token,
        })
    }
}
