use axum::{extract::State, http::StatusCode};

use crate::{error::AppError, interface::state::AppState};

pub async fn healthz(State(state): State<AppState>) -> Result<StatusCode, AppError> {
    state.healthz_service.database_health().await?;

    Ok(StatusCode::OK)
}
