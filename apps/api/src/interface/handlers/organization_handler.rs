use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    domain::dto::{
        auth::LoginInfo,
        organization::{CreateOrgRequest, OrganizationResponse},
    },
    error::AppError,
    interface::state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
    Json(payload): Json<CreateOrgRequest>,
) -> Result<(StatusCode, Json<OrganizationResponse>), AppError> {
    let org = state.organization_service.create(user.id, payload).await?;

    Ok((StatusCode::CREATED, Json(org.into())))
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
    Path(name): Path<String>,
) -> Result<StatusCode, AppError> {
    state.organization_service.delete(user.id, &name).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<LoginInfo>,
) -> Result<Json<Vec<OrganizationResponse>>, AppError> {
    let orgs = state.organization_service.list(user.id).await?;

    Ok(Json(orgs.into_iter().map(Into::into).collect()))
}
