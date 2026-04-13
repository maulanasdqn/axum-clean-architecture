use crate::application::auth::ports::password::PasswordService;
use crate::application::auth::ports::token::TokenService;
use crate::domain::auth::errors::AuthError;
use crate::domain::user::repository::UserRepository;
use tracing::{info, warn};

pub struct LoginCommand {
    pub email: String,
    pub password: String,
}

pub struct AuthTokens {
    pub access_token: String,
    pub refresh_token: String,
}

pub struct LoginUseCase<P, T, R> {
    password_service: P,
    token_service: T,
    user_repository: R,
}

impl<P, T, R> LoginUseCase<P, T, R>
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

    pub async fn execute(&self, cmd: LoginCommand) -> Result<AuthTokens, AuthError> {
        let user = self
            .user_repository
            .find_by_email(&cmd.email)
            .await
            .map_err(|e| AuthError::RepositoryError(e.to_string()))?
            .ok_or_else(|| {
                warn!(email = %cmd.email, "login attempt for unknown email");
                AuthError::InvalidCredentials
            })?;

        let valid = self
            .password_service
            .verify(&cmd.password, &user.password_hash)
            .await
            .map_err(|e| AuthError::PasswordVerificationFailed(e.to_string()))?;

        if !valid {
            warn!(user_id = %user.id, "invalid password on login");
            return Err(AuthError::InvalidCredentials);
        }

        let (access_token, refresh_token) = self
            .token_service
            .generate_auth_tokens(&user.id.to_string())
            .await
            .map_err(|e| AuthError::TokenGenerationFailed(e.to_string()))?;

        info!(user_id = %user.id, "user logged in");
        Ok(AuthTokens {
            access_token,
            refresh_token,
        })
    }
}
