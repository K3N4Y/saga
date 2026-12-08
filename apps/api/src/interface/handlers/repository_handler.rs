use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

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

pub async fn delete(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
    Path((owner, name)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state
        .repository_service
        .delete(user.id, &owner, &name)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
) -> Result<Json<Vec<RepositoryResponse>>, AppError> {
    let repos = state.repository_service.list(user.id).await?;

    Ok(Json(repos.into_iter().map(Into::into).collect()))
}
