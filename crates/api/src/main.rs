pub mod application;
pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod interface;

use crate::infrastructure::database::{create_pool, run_migrations};
use crate::interface::routes::create_router;
use std::error::Error;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenv::dotenv().ok();

    tracing_subscriber::registry().init();

    let pool = match create_pool().await {
        Ok(pool) => {
            if let Err(error) = run_migrations(&pool).await {
                tracing::warn!("Failed to run migrations: {}", error);
            }
        }
        Err(error) => {
            tracing::error!("Failed to create database pool: {}", error);
            return Err(error.into());
        }
    };

    let router = create_router();

    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;

    axum::serve(listener, router).await?;

    Ok(())
}
