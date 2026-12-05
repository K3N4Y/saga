use axum::Router;
use tower_sessions::{MemoryStore, SessionManagerLayer};

pub fn apply(router: Router) -> Router {
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store).with_secure(false);

    router.layer(session_layer)
}
