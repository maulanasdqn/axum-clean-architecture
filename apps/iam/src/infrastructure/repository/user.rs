use crate::domain::user::entity::{NewUser, User, UserPatch};
use crate::domain::user::repository::{RepositoryError, UserRepository};
use crate::infrastructure::repository::entities::user::{
    ActiveModel, Column, Entity as UserEntity, Model,
};
use chrono::Utc;
use paginator_rs::{PaginationParams, PaginatorResponse};
use paginator_sea_orm::PaginateSeaOrm;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Set,
};
use tracing::{debug, error};
use uuid::Uuid;

#[derive(Clone)]
pub struct SeaOrmUserRepository {
    db: DatabaseConnection,
}

impl SeaOrmUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<Model> for User {
    fn from(m: Model) -> Self {
        Self {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            created_at: m.created_at.with_timezone(&Utc),
            updated_at: m.updated_at.with_timezone(&Utc),
        }
    }
}

fn map_db_err(e: DbErr) -> RepositoryError {
    match e {
        DbErr::RecordNotFound(_) => RepositoryError::NotFound,
        other => {
            error!(error = %other, "database operation failed");
            RepositoryError::Database(other.to_string())
        }
    }
}

impl UserRepository for SeaOrmUserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError> {
        let row = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(User::from))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError> {
        let row = UserEntity::find()
            .filter(Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(User::from))
    }

    async fn create(&self, user: NewUser) -> Result<User, RepositoryError> {
        let now = Utc::now().fixed_offset();
        let model = ActiveModel {
            id: Set(user.id),
            email: Set(user.email),
            password_hash: Set(user.password_hash),
            created_at: Set(now),
            updated_at: Set(now),
        };
        let inserted = model.insert(&self.db).await.map_err(|e| match e {
            DbErr::Exec(ref msg) | DbErr::Query(ref msg) if msg.to_string().contains("unique") => {
                RepositoryError::Conflict("email already exists".into())
            }
            other => RepositoryError::Database(other.to_string()),
        })?;
        Ok(User::from(inserted))
    }

    async fn update(&self, id: Uuid, patch: UserPatch) -> Result<User, RepositoryError> {
        let existing = UserEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?
            .ok_or(RepositoryError::NotFound)?;

        let mut active: ActiveModel = existing.into();
        if let Some(email) = patch.email {
            active.email = Set(email);
        }
        if let Some(password_hash) = patch.password_hash {
            active.password_hash = Set(password_hash);
        }
        active.updated_at = Set(Utc::now().fixed_offset());

        let updated = active.update(&self.db).await.map_err(map_db_err)?;
        Ok(User::from(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let res = UserEntity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(map_db_err)?;
        if res.rows_affected == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    async fn list(
        &self,
        params: &PaginationParams,
    ) -> Result<PaginatorResponse<User>, RepositoryError> {
        debug!(?params, "listing users");
        let response = UserEntity::find()
            .paginate_with(&self.db, params)
            .await
            .map_err(|e| {
                error!(error = %e, "user pagination failed");
                RepositoryError::Database(e.to_string())
            })?;

        let mapped: Vec<User> = response.data.into_iter().map(User::from).collect();
        Ok(PaginatorResponse {
            data: mapped,
            meta: response.meta,
        })
    }
}
