use crate::application::services::{
    auth_service::AuthService, healthz_service::HealthzService,
    repository_service::RepositoryService,
};

#[derive(Clone)]
pub struct AppState {
    pub healthz_service: HealthzService,
    pub auth_service: AuthService,
    pub repository_service: RepositoryService,
}
