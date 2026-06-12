use knowflow_api::middleware::{cors::create_cors, logger::create_logger};
use knowflow_api::routes::create_router;
use knowflow_core::config::AppConfig;
use knowflow_repository::cache::Cache;
use knowflow_repository::db::Database;
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "knowflow=debug,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();

    let db = Database::new(&config.database.url, config.database.max_connections).await;
    let cache = Cache::new(&config.redis.url).await;

    let app = create_router(db, cache, config.clone())
        .layer(create_cors())
        .layer(create_logger())
        .fallback_service(ServeDir::new("./static").append_index_html_on_directories(true));

    let addr = SocketAddr::new(
        config.server.host.parse().unwrap(),
        config.server.port,
    );

    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}