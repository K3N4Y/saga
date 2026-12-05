use axum::{extract::Request, middleware::Next, response::Response};
use tower_sessions::Session;

use crate::{domain::dto::auth::LoginInfo, error::AppError};

pub const USER_INFO_KEY: &str = "user_info";

/// Rejects with 401 unless the session holds a user; exposes it as `Extension<LoginInfo>`.
pub async fn require_auth(
    session: Session,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = session
        .get::<LoginInfo>(USER_INFO_KEY)
        .await?
        .ok_or_else(|| AppError::Authentication("not authenticated".into()))?;

    req.extensions_mut().insert(user);

    Ok(next.run(req).await)
}
