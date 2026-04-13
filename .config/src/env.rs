use anyhow::Context;
use std::env;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Env {
    pub database_url: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_access_expiry_seconds: i64,
    pub jwt_refresh_expiry_seconds: i64,
}

static ENV: OnceLock<Env> = OnceLock::new();

impl Env {
    pub fn init() -> anyhow::Result<&'static Self> {
        let _ = dotenvy::dotenv();
        let loaded = Self::load()?;
        Ok(ENV.get_or_init(|| loaded))
    }

    pub fn get() -> &'static Self {
        ENV.get()
            .expect("Env not initialized — call Env::init() at startup")
    }

    fn load() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL").context("DATABASE_URL must be set")?,
            port: env::var("PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(3000),
            jwt_secret: env::var("JWT_SECRET").context("JWT_SECRET must be set")?,
            jwt_access_expiry_seconds: env::var("JWT_ACCESS_EXPIRY_SECONDS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(900),
            jwt_refresh_expiry_seconds: env::var("JWT_REFRESH_EXPIRY_SECONDS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(604800),
        })
    }
}
