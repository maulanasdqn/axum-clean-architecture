use crate::domain::user::entity::{NewUser, User, UserPatch};
use paginator_rs::{PaginationParams, PaginatorResponse};
use std::fmt;
use std::future::Future;
use uuid::Uuid;

#[derive(Debug)]
pub enum RepositoryError {
    NotFound,
    Conflict(String),
    Database(String),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "Entity not found"),
            Self::Conflict(msg) => write!(f, "Conflict: {}", msg),
            Self::Database(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}

pub trait UserRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<User>, RepositoryError>> + Send;

    fn find_by_email(
        &self,
        email: &str,
    ) -> impl Future<Output = Result<Option<User>, RepositoryError>> + Send;

    fn create(
        &self,
        user: NewUser,
    ) -> impl Future<Output = Result<User, RepositoryError>> + Send;

    fn update(
        &self,
        id: Uuid,
        patch: UserPatch,
    ) -> impl Future<Output = Result<User, RepositoryError>> + Send;

    fn delete(&self, id: Uuid) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn list(
        &self,
        params: &PaginationParams,
    ) -> impl Future<Output = Result<PaginatorResponse<User>, RepositoryError>> + Send;
}
