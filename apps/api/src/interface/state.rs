use crate::application::services::{auth_service::AuthService, healthz_service::HealthzService};

#[derive(Clone)]
pub struct AppState {
    pub healthz_service: HealthzService,
    pub auth_service: AuthService,
}
