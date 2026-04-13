use anyhow::Result;
use config::database;
use config::env::Env;
use config::logger;
use iam::AppState;
use iam::domain::permission::entity::{NewPermission, Permission};
use iam::domain::permission::repository::PermissionRepository;
use iam::domain::role::entity::{NewRole, Role};
use iam::domain::role::repository::RoleRepository;
use iam::domain::user::repository::{RepositoryError, UserRepository};
use std::env as std_env;
use tracing::{info, warn};
use uuid::Uuid;

const SUPER_ADMIN_ROLE: &str = "super_admin";

const STANDARD_PERMISSIONS: &[(&str, &str)] = &[
    ("rbac:manage", "Assign roles to users and manage RBAC junctions"),
    ("users:read", "List and view users"),
    ("users:write", "Create, update, and delete users"),
    ("roles:read", "List and view roles"),
    ("roles:write", "Create, update, delete roles and attach permissions"),
    ("permissions:read", "List and view permissions"),
    ("permissions:write", "Create, update, and delete permissions"),
];

#[tokio::main]
async fn main() -> Result<()> {
    let env = Env::init()?;
    logger::init();
    info!("starting bootstrap");

    let db = database::connect().await?;
    let state = AppState::new(
        db,
        env.jwt_secret.clone(),
        env.jwt_access_expiry_seconds,
        env.jwt_refresh_expiry_seconds,
    );

    let permissions = ensure_permissions(&state).await?;
    let role = ensure_super_admin_role(&state).await?;
    attach_all_permissions(&state, &role, &permissions).await?;
    elevate_admin_email_if_present(&state, &role).await?;

    info!("bootstrap complete");
    Ok(())
}

async fn ensure_permissions(state: &AppState) -> Result<Vec<Permission>> {
    let mut result = Vec::with_capacity(STANDARD_PERMISSIONS.len());
    for (name, description) in STANDARD_PERMISSIONS {
        let permission = match state.permission_repository.find_by_name(name).await? {
            Some(p) => {
                info!(name = %name, "permission already exists");
                p
            }
            None => {
                let p = state
                    .permission_repository
                    .create(NewPermission {
                        id: Uuid::new_v4(),
                        name: (*name).to_string(),
                        description: Some((*description).to_string()),
                    })
                    .await?;
                info!(id = %p.id, name = %p.name, "permission created");
                p
            }
        };
        result.push(permission);
    }
    Ok(result)
}

async fn ensure_super_admin_role(state: &AppState) -> Result<Role> {
    match state
        .role_repository
        .find_by_name(SUPER_ADMIN_ROLE)
        .await?
    {
        Some(r) => {
            info!(name = SUPER_ADMIN_ROLE, "role already exists");
            Ok(r)
        }
        None => {
            let r = state
                .role_repository
                .create(NewRole {
                    id: Uuid::new_v4(),
                    name: SUPER_ADMIN_ROLE.to_string(),
                    description: Some(
                        "Holds every standard permission. Assign to elevate a user to admin."
                            .to_string(),
                    ),
                })
                .await?;
            info!(id = %r.id, name = %r.name, "role created");
            Ok(r)
        }
    }
}

async fn attach_all_permissions(
    state: &AppState,
    role: &Role,
    permissions: &[Permission],
) -> Result<()> {
    for permission in permissions {
        match state
            .role_repository
            .attach_permission(role.id, permission.id)
            .await
        {
            Ok(()) => info!(perm = %permission.name, "permission attached to super_admin"),
            Err(RepositoryError::Conflict(_)) => {
                info!(perm = %permission.name, "permission already attached")
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

async fn elevate_admin_email_if_present(state: &AppState, role: &Role) -> Result<()> {
    let Some(email) = std_env::var("ADMIN_EMAIL").ok() else {
        info!(
            "ADMIN_EMAIL not set — skipping elevation. Register a user, then re-run with ADMIN_EMAIL set, or assign the super_admin role via the API."
        );
        return Ok(());
    };

    match state.user_repository.find_by_email(&email).await? {
        Some(user) => match state.role_repository.assign_to_user(user.id, role.id).await {
            Ok(()) => info!(email = %email, user_id = %user.id, "elevated to super_admin"),
            Err(RepositoryError::Conflict(_)) => {
                info!(email = %email, "user already has super_admin role")
            }
            Err(e) => return Err(e.into()),
        },
        None => {
            warn!(
                email = %email,
                "ADMIN_EMAIL user not found — register via POST /auth/register first, then re-run bootstrap"
            );
        }
    }
    Ok(())
}
