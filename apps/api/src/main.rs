pub mod application;
pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod interface;

use crate::application::services::auth_service::AuthService;
use crate::application::services::healthz_service::HealthzService;
use crate::application::services::organization_service::OrganizationService;
use crate::application::services::repository_service::RepositoryService;
use crate::infrastructure::database::{create_pool, run_migrations};
use crate::infrastructure::repositories::healthz_repo::HealthzRepository;
use crate::infrastructure::repositories::organization_repo::OrganizationRepository;
use crate::infrastructure::repositories::repository_repo::RepositoryRepository;
use crate::infrastructure::repositories::user_repo::UserRepository;
use crate::interface::routes::create_router;
use crate::interface::state::AppState;
use std::error::Error;
use std::time::Duration;
use tower_sessions::session_store::ExpiredDeletion;
use tower_sessions_sqlx_store::PostgresStore;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenv::dotenv().ok();

    tracing_subscriber::registry().init();

    let pool = create_pool().await?;
    run_migrations(&pool).await?;

    let healthz_repository = HealthzRepository::new(pool.clone());
    let healthz_service = HealthzService::new(healthz_repository);

    let user_repositoy = UserRepository::new(pool.clone());

    let auth_service = AuthService::new(user_repositoy);

    let organization_service = OrganizationService::new(OrganizationRepository::new(pool.clone()));

    let repository_service = RepositoryService::new(RepositoryRepository::new(pool.clone()));

    let state = AppState {
        healthz_service: healthz_service,
        auth_service: auth_service,
        organization_service,
        repository_service,
    };

    let postgres_store = PostgresStore::new(pool.clone());
    tokio::spawn(
        postgres_store
            .clone()
            .continuously_delete_expired(Duration::from_secs(3600)),
    );
    let router = create_router(state, postgres_store);

    let listener = tokio::net::TcpListener::bind("localhost:8080").await?;

    axum::serve(listener, router).await?;

    Ok(())
}
