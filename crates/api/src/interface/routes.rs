use axum::Router;
use axum::routing::{get, post};

use crate::interface::handlers::{auth_handler, healthz_handler};
use crate::interface::layers;
use crate::interface::state::AppState;

pub fn create_router(state: AppState) -> Router {
    let app = Router::new()
        .route("/healthz", get(healthz_handler::healthz))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/logout", post(auth_handler::logout))
        .route("/auth/me", get(auth_handler::me))
        .with_state(state);

    layers::apply(app)
}
