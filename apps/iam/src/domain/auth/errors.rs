use std::fmt;

#[derive(Debug)]
pub enum AuthError {
    InvalidCredentials,
    EmailAlreadyExists,
    UserNotFound,
    PasswordHashFailed(String),
    PasswordVerificationFailed(String),
    TokenGenerationFailed(String),
    InvalidToken(String),
    RepositoryError(String),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCredentials => write!(f, "Invalid credentials"),
            Self::EmailAlreadyExists => write!(f, "Email already exists"),
            Self::UserNotFound => write!(f, "User not found"),
            Self::PasswordHashFailed(msg) => write!(f, "Password hash failed: {}", msg),
            Self::PasswordVerificationFailed(msg) => {
                write!(f, "Password verification failed: {}", msg)
            }
            Self::TokenGenerationFailed(msg) => write!(f, "Token generation failed: {}", msg),
            Self::InvalidToken(msg) => write!(f, "Invalid token: {}", msg),
            Self::RepositoryError(msg) => write!(f, "Repository error: {}", msg),
        }
    }
}

impl std::error::Error for AuthError {}
