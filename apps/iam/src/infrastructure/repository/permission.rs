use crate::domain::permission::entity::{NewPermission, Permission, PermissionPatch};
use crate::domain::permission::repository::PermissionRepository;
use crate::domain::user::repository::RepositoryError;
use crate::infrastructure::repository::entities::permission::{
    ActiveModel, Column, Entity as PermissionEntity, Model,
};
use crate::infrastructure::repository::entities::role_permission;
use crate::infrastructure::repository::entities::user_role;
use chrono::Utc;
use paginator_rs::{PaginationParams, PaginatorResponse};
use paginator_sea_orm::PaginateSeaOrm;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Set,
};
use tracing::{debug, error};
use uuid::Uuid;

#[derive(Clone)]
pub struct SeaOrmPermissionRepository {
    db: DatabaseConnection,
}

impl SeaOrmPermissionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<Model> for Permission {
    fn from(m: Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            created_at: m.created_at.with_timezone(&Utc),
            updated_at: m.updated_at.with_timezone(&Utc),
        }
    }
}

fn map_db_err(e: DbErr) -> RepositoryError {
    match e {
        DbErr::RecordNotFound(_) => RepositoryError::NotFound,
        other => {
            error!(error = %other, "permission repository database error");
            RepositoryError::Database(other.to_string())
        }
    }
}

fn map_unique_or_db(e: DbErr) -> RepositoryError {
    match &e {
        DbErr::Exec(msg) | DbErr::Query(msg) if msg.to_string().contains("unique") => {
            RepositoryError::Conflict("name already exists".into())
        }
        _ => map_db_err(e),
    }
}

impl PermissionRepository for SeaOrmPermissionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Permission>, RepositoryError> {
        let row = PermissionEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(Permission::from))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Permission>, RepositoryError> {
        let row = PermissionEntity::find()
            .filter(Column::Name.eq(name))
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(Permission::from))
    }

    async fn create(&self, permission: NewPermission) -> Result<Permission, RepositoryError> {
        let now = Utc::now().fixed_offset();
        let model = ActiveModel {
            id: Set(permission.id),
            name: Set(permission.name),
            description: Set(permission.description),
            created_at: Set(now),
            updated_at: Set(now),
        };
        let inserted = model.insert(&self.db).await.map_err(map_unique_or_db)?;
        Ok(Permission::from(inserted))
    }

    async fn update(
        &self,
        id: Uuid,
        patch: PermissionPatch,
    ) -> Result<Permission, RepositoryError> {
        let existing = PermissionEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?
            .ok_or(RepositoryError::NotFound)?;

        let mut active: ActiveModel = existing.into();
        if let Some(name) = patch.name {
            active.name = Set(name);
        }
        if let Some(description) = patch.description {
            active.description = Set(description);
        }
        active.updated_at = Set(Utc::now().fixed_offset());

        let updated = active.update(&self.db).await.map_err(map_unique_or_db)?;
        Ok(Permission::from(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let res = PermissionEntity::delete_by_id(id)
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
    ) -> Result<PaginatorResponse<Permission>, RepositoryError> {
        debug!(?params, "listing permissions");
        let response = PermissionEntity::find()
            .paginate_with(&self.db, params)
            .await
            .map_err(|e| {
                error!(error = %e, "permission pagination failed");
                RepositoryError::Database(e.to_string())
            })?;
        let mapped: Vec<Permission> = response.data.into_iter().map(Permission::from).collect();
        Ok(PaginatorResponse {
            data: mapped,
            meta: response.meta,
        })
    }

    async fn find_for_user(&self, user_id: Uuid) -> Result<Vec<Permission>, RepositoryError> {
        let role_ids: Vec<Uuid> = user_role::Entity::find()
            .filter(user_role::Column::UserId.eq(user_id))
            .all(&self.db)
            .await
            .map_err(map_db_err)?
            .into_iter()
            .map(|r| r.role_id)
            .collect();

        if role_ids.is_empty() {
            return Ok(Vec::new());
        }

        let permission_ids: Vec<Uuid> = role_permission::Entity::find()
            .filter(role_permission::Column::RoleId.is_in(role_ids))
            .all(&self.db)
            .await
            .map_err(map_db_err)?
            .into_iter()
            .map(|r| r.permission_id)
            .collect();

        if permission_ids.is_empty() {
            return Ok(Vec::new());
        }

        let rows = PermissionEntity::find()
            .filter(Column::Id.is_in(permission_ids))
            .all(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(rows.into_iter().map(Permission::from).collect())
    }
}
