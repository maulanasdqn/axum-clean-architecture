use crate::domain::permission::repository::PermissionRepository;
use crate::presentation::error::AppError;
use crate::presentation::middleware::auth::AuthenticatedUser;
use crate::presentation::state::AppState;
use tracing::warn;

pub async fn ensure_permission(
    state: &AppState,
    actor: &AuthenticatedUser,
    permission: &str,
) -> Result<(), AppError> {
    let perms = state
        .permission_repository
        .find_for_user(actor.id)
        .await
        .map_err(AppError::from)?;
    if !perms.iter().any(|p| p.name == permission) {
        warn!(user_id = %actor.id, perm = %permission, "permission denied");
        return Err(AppError::Forbidden);
    }
    Ok(())
}
