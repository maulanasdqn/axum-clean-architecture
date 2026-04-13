use crate::infrastructure::auth::argon2_service::Argon2PasswordService;
use crate::infrastructure::auth::jwt_service::JwtTokenService;
use crate::infrastructure::repository::permission::SeaOrmPermissionRepository;
use crate::infrastructure::repository::role::SeaOrmRoleRepository;
use crate::infrastructure::repository::user::SeaOrmUserRepository;
use sea_orm::DatabaseConnection;

#[derive(Clone)]
pub struct AppState {
    pub password_service: Argon2PasswordService,
    pub token_service: JwtTokenService,
    pub user_repository: SeaOrmUserRepository,
    pub role_repository: SeaOrmRoleRepository,
    pub permission_repository: SeaOrmPermissionRepository,
}

impl AppState {
    pub fn new(
        db: DatabaseConnection,
        jwt_secret: String,
        jwt_access_expiry_seconds: i64,
        jwt_refresh_expiry_seconds: i64,
    ) -> Self {
        Self {
            password_service: Argon2PasswordService::new(),
            token_service: JwtTokenService::new(
                jwt_secret,
                jwt_access_expiry_seconds,
                jwt_refresh_expiry_seconds,
            ),
            user_repository: SeaOrmUserRepository::new(db.clone()),
            role_repository: SeaOrmRoleRepository::new(db.clone()),
            permission_repository: SeaOrmPermissionRepository::new(db),
        }
    }
}
