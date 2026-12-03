use axum::Router;
use axum::routing::get;

pub fn create_router() -> Router {
    Router::new()
        .route("/healthz", get(|| async { "Healthy!" }))
        .with_state()
}