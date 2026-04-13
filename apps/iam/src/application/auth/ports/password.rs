use std::fmt;
use std::future::Future;

#[derive(Debug)]
pub enum PasswordError {
    HashError(String),
    VerificationError(String),
}

impl fmt::Display for PasswordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HashError(msg) => write!(f, "Failed to hash password: {}", msg),
            Self::VerificationError(msg) => write!(f, "Failed to verify password: {}", msg),
        }
    }
}

impl std::error::Error for PasswordError {}

pub trait PasswordService: Send + Sync {
    fn hash(
        &self,
        password: &str,
    ) -> impl Future<Output = Result<String, PasswordError>> + Send;
    fn verify(
        &self,
        password: &str,
        hash: &str,
    ) -> impl Future<Output = Result<bool, PasswordError>> + Send;
}
