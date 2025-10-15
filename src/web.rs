use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use sqlx::PgPool;

use crate::config::Config;

pub async fn start_server(config: Config, db_pool: PgPool) -> anyhow::Result<()> {
    let web_host = config.web_host.clone();
    let web_port = config.web_port;
    
    let app = Router::new()
        .route("/", get(index_handler))
        .route("/api/health", get(health_handler))
        .nest_service("/static", ServeDir::new("static"))
        .layer(CorsLayer::permissive())
        .with_state(AppState { config, db_pool });

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", web_host, web_port)).await?;
    println!("Server running on http://{}:{}", web_host, web_port);
    
    // Convert tokio listener to std listener
    let std_listener = listener.into_std()?;
    let server = hyper::Server::from_tcp(std_listener)?
        .serve(app.into_make_service());
    
    server.await?;
    Ok(())
}

#[derive(Clone)]
struct AppState {
    config: Config,
    db_pool: PgPool,
}

async fn index_handler() -> impl IntoResponse {
    Html(include_str!("../templates/index.html"))
}

async fn health_handler(State(state): State<AppState>) -> impl IntoResponse {
    // Test database connection
    match sqlx::query("SELECT 1").fetch_one(&state.db_pool).await {
        Ok(_) => (StatusCode::OK, "OK"),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "Database connection failed"),
    }
}