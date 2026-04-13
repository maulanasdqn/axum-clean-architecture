use anyhow::Result;
use axum::{Router, routing::get};
use config::database;
use config::env::Env;
use config::logger;
use config::server::AppServer;
use iam::AppState;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let env = Env::init()?;
    logger::init();
    info!("Starting API Gateway");

    let db = database::connect().await?;
    let state = AppState::new(
        db,
        env.jwt_secret.clone(),
        env.jwt_access_expiry_seconds,
        env.jwt_refresh_expiry_seconds,
    );

    let v1 = Router::new().nest("/iam", iam::build_router(state));
    let api = Router::new().nest("/v1", v1);
    let app_router = Router::new()
        .route("/", get(|| async { "System OK" }))
        .nest("/api", api);
    let server = AppServer::new(env.port, app_router);

    server.run().await
}
