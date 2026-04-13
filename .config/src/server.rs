use axum::{
    Router,
    http::{Method, header},
};
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

pub struct AppServer {
    port: u16,
    router: Router,
}

impl AppServer {
    pub fn new(port: u16, router: Router) -> Self {
        Self { port, router }
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);

        let app = self.router.layer(cors).layer(TraceLayer::new_for_http());
        let addr = format!("0.0.0.0:{}", self.port);
        let listener = TcpListener::bind(&addr).await?;

        tracing::info!("http://{}", addr);

        axum::serve(listener, app).await?;
        Ok(())
    }
}
