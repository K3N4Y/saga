use crate::application::services::{
    auth_service::AuthService, healthz_service::HealthzService,
    organization_service::OrganizationService, repository_service::RepositoryService,
};

#[derive(Clone)]
pub struct AppState {
    pub healthz_service: HealthzService,
    pub auth_service: AuthService,
    pub organization_service: OrganizationService,
    pub repository_service: RepositoryService,
}
