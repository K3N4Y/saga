use axum::{Extension, Json, extract::State, http::StatusCode};

use crate::{
    domain::dto::{
        auth::LoginInfo,
        repository::{CreateRepoRequest, RepositoryResponse},
    },
    error::AppError,
    interface::state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
    Json(payload): Json<CreateRepoRequest>,
) -> Result<(StatusCode, Json<RepositoryResponse>), AppError> {
    let repo = state.repository_service.create(user.id, payload).await?;

    Ok((StatusCode::CREATED, Json(repo.into())))
}
