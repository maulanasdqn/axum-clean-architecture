use crate::env::Env;
use anyhow::Context;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;

pub async fn connect() -> anyhow::Result<DatabaseConnection> {
    let url = &Env::get().database_url;

    let mut opt = ConnectOptions::new(url);
    opt.max_connections(20)
        .min_connections(2)
        .connect_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(60))
        .sqlx_logging(false);

    Database::connect(opt)
        .await
        .context("failed to connect to database")
}
