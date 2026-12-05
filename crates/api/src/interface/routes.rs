use axum::Router;
use axum::middleware::from_fn;
use axum::routing::{get, post};

use crate::interface::handlers::{auth_handler, healthz_handler};
use crate::interface::layers::{self, SessionStore};
use crate::interface::middleware::auth::require_auth;
use crate::interface::state::AppState;

pub fn create_router(state: AppState, session_store: SessionStore) -> Router {
    let protected = Router::new()
        .route("/auth/me", get(auth_handler::me))
        .route_layer(from_fn(require_auth));

    let app = Router::new()
        .route("/healthz", get(healthz_handler::healthz))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/logout", post(auth_handler::logout))
        .merge(protected)
        .with_state(state);

    layers::apply(app, session_store)
}
