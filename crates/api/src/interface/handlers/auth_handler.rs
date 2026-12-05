use axum::{Json, extract::State};
use tower_sessions::Session;

use crate::{
    domain::dto::auth::{LoginInfo, LoginRequest},
    error::AppError,
    interface::state::AppState,
};

pub async fn login(
    State(state): State<AppState>,
    session: Session,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginInfo>, AppError> {
    let info = state.auth_service.login(payload).await?;

    session.cycle_id().await?;
    session.insert("user_info", &info).await?;

    Ok(Json(info))
}
