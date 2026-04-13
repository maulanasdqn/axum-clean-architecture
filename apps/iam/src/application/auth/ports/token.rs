use std::fmt::{self, Display, Formatter};
use std::future::Future;

#[derive(Debug)]
pub enum TokenError {
    GenerationFailed(String),
    InvalidToken(String),
    ExpiredToken,
}

impl Display for TokenError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::GenerationFailed(msg) => write!(f, "Token generation failed: {}", msg),
            Self::InvalidToken(msg) => write!(f, "Invalid token: {}", msg),
            Self::ExpiredToken => write!(f, "Token expired"),
        }
    }
}

impl std::error::Error for TokenError {}

pub trait TokenService: Send + Sync {
    fn generate_auth_tokens(
        &self,
        user_id: &str,
    ) -> impl Future<Output = Result<(String, String), TokenError>> + Send;

    fn verify_access_token(&self, token: &str) -> Result<String, TokenError>;
}
