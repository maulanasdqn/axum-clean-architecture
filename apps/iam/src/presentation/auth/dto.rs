use crate::application::auth::use_cases::login::{AuthTokens, LoginCommand};
use crate::application::auth::use_cases::register::RegisterCommand;
use serde::{Deserialize, Serialize};
use zod_rs::prelude::*;

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct AuthLoginRequest {
    #[zod(email)]
    pub email: String,

    #[zod(min_length(8), max_length(128))]
    pub password: String,
}

impl From<AuthLoginRequest> for LoginCommand {
    fn from(req: AuthLoginRequest) -> Self {
        Self {
            email: req.email,
            password: req.password,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct AuthRegisterRequest {
    #[zod(email)]
    pub email: String,

    #[zod(min_length(8), max_length(128))]
    pub password: String,
}

impl From<AuthRegisterRequest> for RegisterCommand {
    fn from(req: AuthRegisterRequest) -> Self {
        Self {
            email: req.email,
            password: req.password,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuthTokenResponse {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct AuthLoginResponse {
    pub token: AuthTokenResponse,
}

impl From<AuthTokens> for AuthLoginResponse {
    fn from(tokens: AuthTokens) -> Self {
        Self {
            token: AuthTokenResponse {
                access_token: tokens.access_token,
                refresh_token: tokens.refresh_token,
            },
        }
    }
}
