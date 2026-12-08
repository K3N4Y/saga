use axum::Router;
use axum::middleware::from_fn;
use axum::routing::{delete, get, post};

use crate::interface::handlers::{auth_handler, healthz_handler, repository_handler};
use crate::interface::layers;
use crate::interface::middleware::auth::require_auth;
use crate::interface::state::AppState;
use tower_sessions_sqlx_store::PostgresStore;

pub fn create_router(state: AppState, session_store: PostgresStore) -> Router {
    let protected = Router::new()
        .route("/auth/me", get(auth_handler::me))
        .route(
            "/repos",
            get(repository_handler::list).post(repository_handler::create),
        )
        .route(
            "/repos/{id}",
            delete(repository_handler::delete).patch(repository_handler::rename),
        )
        .route_layer(from_fn(require_auth));

    let app = Router::new()
        .route("/healthz", get(healthz_handler::healthz))
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/logout", post(auth_handler::logout))
        .merge(protected)
        .with_state(state);

    layers::apply(app, session_store)
}
