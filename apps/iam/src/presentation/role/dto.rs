use crate::application::role::use_cases::create::CreateRoleCommand;
use crate::application::role::use_cases::update::UpdateRoleCommand;
use crate::domain::role::entity::Role;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct CreateRoleRequest {
    #[zod(min_length(1), max_length(64))]
    pub name: String,

    #[serde(default)]
    pub description: Option<String>,
}

impl From<CreateRoleRequest> for CreateRoleCommand {
    fn from(req: CreateRoleRequest) -> Self {
        Self {
            name: req.name,
            description: req.description,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateRoleRequest {
    #[serde(default)]
    pub name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
}

impl UpdateRoleRequest {
    pub fn into_command(self, id: Uuid) -> UpdateRoleCommand {
        UpdateRoleCommand {
            id,
            name: self.name,
            description: self.description,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RoleResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Role> for RoleResponse {
    fn from(r: Role) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
