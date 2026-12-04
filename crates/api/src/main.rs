pub mod application;
pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod interface;

use crate::application::services::healthz_service::HealthzService;
use crate::infrastructure::database::{create_pool, run_migrations};
use crate::infrastructure::repositories::healthz_repo::HealthzRepository;
use crate::interface::routes::create_router;
use crate::interface::state::AppState;
use std::error::Error;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenv::dotenv().ok();

    tracing_subscriber::registry().init();

    let pool = create_pool().await?;
    run_migrations(&pool).await?;

    let healthz_repository = HealthzRepository::new(pool.clone());
    let healthz_service = HealthzService::new(healthz_repository);

    let state = AppState {
        healthz_service: healthz_service,
    };

    let router = create_router(state);

    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;

    axum::serve(listener, router).await?;

    Ok(())
}
