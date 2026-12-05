use axum::Router;
use tower_sessions::{CachingSessionStore, Expiry, SessionManagerLayer, cookie::time::Duration};
use tower_sessions_moka_store::MokaStore;
use tower_sessions_sqlx_store::PostgresStore;

pub type SessionStore = CachingSessionStore<MokaStore, PostgresStore>;

pub fn apply(router: Router, store: SessionStore) -> Router {
    let session_layer = SessionManagerLayer::new(store)
        .with_secure(false)
        .with_expiry(Expiry::OnInactivity(Duration::days(7)))
        .with_always_save(true);

    router.layer(session_layer)
}
