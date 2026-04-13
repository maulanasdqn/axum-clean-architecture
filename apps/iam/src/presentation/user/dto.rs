use crate::application::user::use_cases::create::CreateUserCommand;
use crate::application::user::use_cases::update::UpdateUserCommand;
use crate::domain::user::entity::User;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct CreateUserRequest {
    #[zod(email)]
    pub email: String,

    #[zod(min_length(8), max_length(128))]
    pub password: String,
}

impl From<CreateUserRequest> for CreateUserCommand {
    fn from(req: CreateUserRequest) -> Self {
        Self {
            email: req.email,
            password: req.password,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct UpdateUserRequest {
    #[serde(default)]
    #[zod(email)]
    pub email: Option<String>,

    #[serde(default)]
    #[zod(min_length(8), max_length(128))]
    pub password: Option<String>,
}

impl UpdateUserRequest {
    pub fn into_command(self, id: Uuid) -> UpdateUserCommand {
        UpdateUserCommand {
            id,
            email: self.email,
            password: self.password,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            email: u.email,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}
