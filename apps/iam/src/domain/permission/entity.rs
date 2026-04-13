use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewPermission {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Default)]
pub struct PermissionPatch {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}
