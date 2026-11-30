use actix_web::{HttpResponse, ResponseError, http::StatusCode};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Not found")]
    NotFound,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Bad request")]
    BadRequest(String),
    #[error("Database error")]
    Database(#[from] sqlx::Error),
    #[error("Error rendering template")]
    Template(#[from] askama::Error),
    #[error("Internal Server Error")]
    Internal(String),
}

impl ResponseError for AppError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Database(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,
            AppError::Database(_) | AppError::Template(_) | AppError::Internal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        let status = self.status_code();
        if status.is_server_error() {
            tracing::error!(error = ?self, "Server error with the request");
        } else {
            tracing::warn!(error = ?self, "Client error");
        }
        HttpResponse::build(status)
            .content_type("text/html; charset=utf-8")
            .body(format!(
                "<h1>{} {}</h1><p>{}</p><a href=\"/\">Wróć na stronę główną</a>",
                status.as_u16(),
                status.canonical_reason().unwrap_or("Error!"),
                self
            ))
    }
}
