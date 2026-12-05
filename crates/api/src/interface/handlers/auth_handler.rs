use axum::{Json, extract::State, http::StatusCode};
use tower_sessions::Session;

use crate::{
    domain::dto::auth::{LoginInfo, LoginRequest},
    error::AppError,
    interface::state::AppState,
};

const USER_INFO_KEY: &str = "user_info";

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

pub async fn logout(session: Session) -> Result<StatusCode, AppError> {
    session.flush().await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(session: Session) -> Result<Json<LoginInfo>, AppError> {
    session
        .get::<LoginInfo>(USER_INFO_KEY)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::Authentication("not authenticated".into()))
}
