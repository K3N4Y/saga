use crate::application::services::healthz_service::HealthzService;

#[derive(Clone)]
pub struct AppState {
    pub healthz_service: HealthzService,
}
