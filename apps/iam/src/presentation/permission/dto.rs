use crate::application::permission::use_cases::create::CreatePermissionCommand;
use crate::application::permission::use_cases::update::UpdatePermissionCommand;
use crate::domain::permission::entity::Permission;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

#[derive(Debug, Serialize, Deserialize, ZodSchema)]
pub struct CreatePermissionRequest {
    #[zod(min_length(1), max_length(64))]
    pub name: String,

    #[serde(default)]
    pub description: Option<String>,
}

impl From<CreatePermissionRequest> for CreatePermissionCommand {
    fn from(req: CreatePermissionRequest) -> Self {
        Self {
            name: req.name,
            description: req.description,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdatePermissionRequest {
    #[serde(default)]
    pub name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
}

impl UpdatePermissionRequest {
    pub fn into_command(self, id: Uuid) -> UpdatePermissionCommand {
        UpdatePermissionCommand {
            id,
            name: self.name,
            description: self.description,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PermissionResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Permission> for PermissionResponse {
    fn from(p: Permission) -> Self {
        Self {
            id: p.id,
            name: p.name,
            description: p.description,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}
