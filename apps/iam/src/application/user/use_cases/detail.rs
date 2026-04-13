use crate::domain::auth::errors::AuthError;
use crate::domain::user::entity::User;
use crate::domain::user::repository::UserRepository;
use uuid::Uuid;

pub struct UserDetailQuery {
    pub id: Uuid,
}

pub struct UserDetailUseCase<R> {
    user_repository: R,
}

impl<R> UserDetailUseCase<R>
where
    R: UserRepository,
{
    pub fn new(user_repository: R) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, query: UserDetailQuery) -> Result<User, AuthError> {
        self.user_repository
            .find_by_id(query.id)
            .await
            .map_err(|e| AuthError::RepositoryError(e.to_string()))?
            .ok_or(AuthError::UserNotFound)
    }
}
