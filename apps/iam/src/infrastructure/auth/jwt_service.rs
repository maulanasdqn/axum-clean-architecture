use crate::application::auth::ports::token::{TokenError, TokenService};
use chrono::{Duration, Utc};
use jsonwebtoken::{
    DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::ErrorKind,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct JwtTokenService {
    secret: Vec<u8>,
    access_expiry: Duration,
    refresh_expiry: Duration,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub typ: String,
}

impl JwtTokenService {
    pub fn new(secret: String, access_expiry_seconds: i64, refresh_expiry_seconds: i64) -> Self {
        Self {
            secret: secret.into_bytes(),
            access_expiry: Duration::seconds(access_expiry_seconds),
            refresh_expiry: Duration::seconds(refresh_expiry_seconds),
        }
    }

    fn issue(&self, sub: &str, expiry: Duration, typ: &str) -> Result<String, TokenError> {
        let now = Utc::now();
        let claims = Claims {
            sub: sub.to_string(),
            exp: (now + expiry).timestamp(),
            iat: now.timestamp(),
            typ: typ.to_string(),
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(&self.secret),
        )
        .map_err(|e| TokenError::GenerationFailed(e.to_string()))
    }
}

impl TokenService for JwtTokenService {
    async fn generate_auth_tokens(&self, user_id: &str) -> Result<(String, String), TokenError> {
        let access = self.issue(user_id, self.access_expiry, "access")?;
        let refresh = self.issue(user_id, self.refresh_expiry, "refresh")?;
        Ok((access, refresh))
    }

    fn verify_access_token(&self, token: &str) -> Result<String, TokenError> {
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(&self.secret),
            &Validation::default(),
        )
        .map_err(|e| match e.kind() {
            ErrorKind::ExpiredSignature => TokenError::ExpiredToken,
            _ => TokenError::InvalidToken(e.to_string()),
        })?;

        if data.claims.typ != "access" {
            return Err(TokenError::InvalidToken("not an access token".into()));
        }
        Ok(data.claims.sub)
    }
}
