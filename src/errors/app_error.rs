use axum::http::StatusCode;
use thiserror::Error;
use axum::response::IntoResponse;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Not found")]
    NotFound,

    #[error("Conflict")]
    Conflict,

    #[error("Internal server error")]
    Internal,
}

// Convert sqlx::Error into AppError
impl From<sqlx::Error> for AppError {
    fn from(_err: sqlx::Error) -> Self {
        // You can inspect _err.kind() if you want finer mapping
        AppError::Internal
    }
}

// Convert AppError into Axum response
impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, msg) = match &self {
            AppError::Validation(m) => (StatusCode::BAD_REQUEST, m.clone()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".into()),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found".into()),
            AppError::Conflict => (StatusCode::CONFLICT, "Conflict".into()),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".into()),
        };

        let body = axum::Json(serde_json::json!({ "error": msg }));
        (status, body).into_response()
    }
}
