use crate::domain::role::entity::{NewRole, Role, RolePatch};
use crate::domain::role::repository::RoleRepository;
use crate::domain::user::repository::RepositoryError;
use crate::infrastructure::repository::entities::role::{
    ActiveModel, Column, Entity as RoleEntity, Model,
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
pub struct SeaOrmRoleRepository {
    db: DatabaseConnection,
}

impl SeaOrmRoleRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<Model> for Role {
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
            error!(error = %other, "role repository database error");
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

impl RoleRepository for SeaOrmRoleRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Role>, RepositoryError> {
        let row = RoleEntity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(Role::from))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Role>, RepositoryError> {
        let row = RoleEntity::find()
            .filter(Column::Name.eq(name))
            .one(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(Role::from))
    }

    async fn create(&self, role: NewRole) -> Result<Role, RepositoryError> {
        let now = Utc::now().fixed_offset();
        let model = ActiveModel {
            id: Set(role.id),
            name: Set(role.name),
            description: Set(role.description),
            created_at: Set(now),
            updated_at: Set(now),
        };
        let inserted = model.insert(&self.db).await.map_err(map_unique_or_db)?;
        Ok(Role::from(inserted))
    }

    async fn update(&self, id: Uuid, patch: RolePatch) -> Result<Role, RepositoryError> {
        let existing = RoleEntity::find_by_id(id)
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
        Ok(Role::from(updated))
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let res = RoleEntity::delete_by_id(id)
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
    ) -> Result<PaginatorResponse<Role>, RepositoryError> {
        debug!(?params, "listing roles");
        let response = RoleEntity::find()
            .paginate_with(&self.db, params)
            .await
            .map_err(|e| {
                error!(error = %e, "role pagination failed");
                RepositoryError::Database(e.to_string())
            })?;
        let mapped: Vec<Role> = response.data.into_iter().map(Role::from).collect();
        Ok(PaginatorResponse {
            data: mapped,
            meta: response.meta,
        })
    }

    async fn assign_to_user(&self, user_id: Uuid, role_id: Uuid) -> Result<(), RepositoryError> {
        let now = Utc::now().fixed_offset();
        let active = user_role::ActiveModel {
            user_id: Set(user_id),
            role_id: Set(role_id),
            created_at: Set(now),
        };
        active.insert(&self.db).await.map_err(|e| match &e {
            DbErr::Exec(msg) | DbErr::Query(msg) if msg.to_string().contains("unique") => {
                RepositoryError::Conflict("role already assigned".into())
            }
            DbErr::Exec(msg) | DbErr::Query(msg) if msg.to_string().contains("foreign") => {
                RepositoryError::NotFound
            }
            _ => map_db_err(e),
        })?;
        Ok(())
    }

    async fn remove_from_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let res = user_role::Entity::delete_many()
            .filter(user_role::Column::UserId.eq(user_id))
            .filter(user_role::Column::RoleId.eq(role_id))
            .exec(&self.db)
            .await
            .map_err(map_db_err)?;
        if res.rows_affected == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    async fn list_for_user(&self, user_id: Uuid) -> Result<Vec<Role>, RepositoryError> {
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

        let rows = RoleEntity::find()
            .filter(Column::Id.is_in(role_ids))
            .all(&self.db)
            .await
            .map_err(map_db_err)?;
        Ok(rows.into_iter().map(Role::from).collect())
    }

    async fn attach_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let now = Utc::now().fixed_offset();
        let active = role_permission::ActiveModel {
            role_id: Set(role_id),
            permission_id: Set(permission_id),
            created_at: Set(now),
        };
        active.insert(&self.db).await.map_err(|e| match &e {
            DbErr::Exec(msg) | DbErr::Query(msg) if msg.to_string().contains("unique") => {
                RepositoryError::Conflict("permission already attached".into())
            }
            DbErr::Exec(msg) | DbErr::Query(msg) if msg.to_string().contains("foreign") => {
                RepositoryError::NotFound
            }
            _ => map_db_err(e),
        })?;
        Ok(())
    }

    async fn detach_permission(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let res = role_permission::Entity::delete_many()
            .filter(role_permission::Column::RoleId.eq(role_id))
            .filter(role_permission::Column::PermissionId.eq(permission_id))
            .exec(&self.db)
            .await
            .map_err(map_db_err)?;
        if res.rows_affected == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }
}
