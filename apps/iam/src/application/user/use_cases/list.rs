use crate::domain::auth::errors::AuthError;
use crate::domain::user::entity::User;
use crate::domain::user::repository::UserRepository;
use paginator_rs::{PaginationParams, PaginatorResponse};

pub struct ListUsersUseCase<R> {
    user_repository: R,
}

impl<R> ListUsersUseCase<R>
where
    R: UserRepository,
{
    pub fn new(user_repository: R) -> Self {
        Self { user_repository }
    }

    pub async fn execute(
        &self,
        params: PaginationParams,
    ) -> Result<PaginatorResponse<User>, AuthError> {
        self.user_repository
            .list(&params)
            .await
            .map_err(|e| AuthError::RepositoryError(e.to_string()))
    }
}
