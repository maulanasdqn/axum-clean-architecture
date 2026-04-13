use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewRole {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Default)]
pub struct RolePatch {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}
