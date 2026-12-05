use axum::{Extension, Json, extract::State, http::StatusCode};
use tower_sessions::Session;

use crate::{
    domain::dto::auth::{LoginInfo, LoginRequest},
    error::AppError,
    interface::{middleware::auth::USER_INFO_KEY, state::AppState},
};

pub async fn login(
    State(state): State<AppState>,
    session: Session,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginInfo>, AppError> {
    let info = state.auth_service.login(payload).await?;

    session.cycle_id().await?;
    session.insert(USER_INFO_KEY, &info).await?;

    Ok(Json(info))
}

// ponytail: session-only, no service; add AuthService methods when logout/me touch the DB
pub async fn logout(session: Session) -> Result<StatusCode, AppError> {
    session.flush().await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(Extension(user): Extension<LoginInfo>) -> Json<LoginInfo> {
    Json(user)
}
