use std::net::SocketAddr;
use sqlx::PgPool;
use crate::config::{AppState, Config};
use tracing_subscriber::EnvFilter;

pub mod handlers;
pub mod services;
pub mod repositories;
pub mod config;
pub mod middleware;
pub mod routes;
pub mod models;
pub mod utils;
pub mod errors;

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();
}

#[tokio::main]
async fn main() {
    // Load config from environment
    let config = Config::from_env();
    init_tracing();

    // Create DB pool
    let db = PgPool::connect_lazy(&config.database_url).unwrap();

    // Plain AppState (no Arc wrapping)
    let state = AppState {
        db,
        jwt_secret: config.jwt_secret.clone(),
        port: config.port,
    };

    // Build routes and attach state
    let app = routes::create_routes(state.db.clone()).with_state(state);

    // Bind to configured port
    let addr = SocketAddr::from(([127, 0, 0, 1], config.port));
    tracing::info!("Server running on http://{}", addr);

    // Axum 0.7 startup
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
