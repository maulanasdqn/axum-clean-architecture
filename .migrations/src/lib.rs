pub use sea_orm_migration::prelude::*;

pub mod m20260413_000001_create_users;
pub mod m20260414_000001_create_roles;
pub mod m20260414_000002_create_permissions;
pub mod m20260414_000003_create_user_roles;
pub mod m20260414_000004_create_role_permissions;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260413_000001_create_users::Migration),
            Box::new(m20260414_000001_create_roles::Migration),
            Box::new(m20260414_000002_create_permissions::Migration),
            Box::new(m20260414_000003_create_user_roles::Migration),
            Box::new(m20260414_000004_create_role_permissions::Migration),
        ]
    }
}
