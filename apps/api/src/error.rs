use axum::{Json, http::StatusCode, response::IntoResponse, response::Response};
use serde::{Deserialize, Serialize};
use sqlx::Error;
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorDetail {
    code: String,
    message: String,
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(String),
    #[error("authentication error: {0}")]
    Authentication(String),
    #[error("session error: {0}")]
    Session(#[from] tower_sessions::session::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::Database(msg) => {
                tracing::error!("database error: {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    String::from("database error"),
                    String::from("internal server error"),
                )
            }
            AppError::Authentication(msg) => (
                StatusCode::UNAUTHORIZED,
                String::from("authentication error"),
                msg,
            ),
            AppError::Session(e) => {
                tracing::error!("session error: {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    String::from("session error"),
                    String::from("internal server error"),
                )
            }
        };

        let body = ErrorDetail {
            code: code,
            message: message,
        };

        (status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(value: Error) -> Self {
        match value {
            _ => AppError::Database(value.to_string()),
        }
    }
}
