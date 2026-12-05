use axum::Router;
use axum::routing::get;

use crate::interface::handlers::healthz_handler;
use crate::interface::layers;
use crate::interface::state::AppState;

pub fn create_router(state: AppState) -> Router {
    let app = Router::new()
        .route("/healthz", get(healthz_handler::healthz))
        .with_state(state);

    layers::apply(app)
}
