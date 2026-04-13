use crate::application::auth::ports::password::{PasswordError, PasswordService};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use tokio::task::spawn_blocking;

#[derive(Clone)]
pub struct Argon2PasswordService;

impl Default for Argon2PasswordService {
    fn default() -> Self {
        Self::new()
    }
}

impl Argon2PasswordService {
    pub fn new() -> Self {
        Self {}
    }
}

impl PasswordService for Argon2PasswordService {
    async fn hash(&self, password: &str) -> Result<String, PasswordError> {
        let password_owned = password.to_string();

        spawn_blocking(move || {
            let salt = SaltString::generate(&mut OsRng);
            let argon2 = Argon2::default();
            argon2
                .hash_password(password_owned.as_bytes(), &salt)
                .map(|hash| hash.to_string())
                .map_err(|e| PasswordError::HashError(e.to_string()))
        })
        .await
        .map_err(|e| PasswordError::HashError(format!("Tokio panic: {}", e)))?
    }

    async fn verify(&self, password: &str, hash: &str) -> Result<bool, PasswordError> {
        let password_owned = password.to_string();
        let hash_owned = hash.to_string();

        spawn_blocking(move || {
            let parsed_hash = PasswordHash::new(&hash_owned)
                .map_err(|e| PasswordError::VerificationError(e.to_string()))?;

            let argon2 = Argon2::default();
            Ok(argon2
                .verify_password(password_owned.as_bytes(), &parsed_hash)
                .is_ok())
        })
        .await
        .map_err(|e| PasswordError::VerificationError(format!("Tokio panic: {}", e)))?
    }
}
