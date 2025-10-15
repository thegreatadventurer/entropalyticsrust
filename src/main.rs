mod config;
mod database;
mod web;

use anyhow::Result;
use config::Config;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    info!("Starting Entropia Universe Analyzer");
    
    // Load configuration
    let config = Config::load()?;
    
    // Test database connection
    info!("Testing database connection...");
    let db_pool = database::create_pool(&config.database_url).await?;
    database::run_migrations(&db_pool).await?;
    info!("Database connection successful!");
    
    // Test a simple query
    let result: (i32,) = sqlx::query_as("SELECT 1 as test")
        .fetch_one(&db_pool)
        .await?;
    
    info!("Database test query result: {}", result.0);
    
    // Start web server
    info!("Starting web server on {}:{}", config.web_host, config.web_port);
    web::start_server(config, db_pool).await?;
    
    Ok(())
}