use actix_web::{HttpResponse, ResponseError};
use domain::error::DomainError;
use serde::Serialize;
use std::fmt;

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code:    String,
    pub message: String,
}

/// Wrapper so DomainError implements actix ResponseError.
#[derive(Debug)]
pub struct AppError(pub DomainError);

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match &self.0 {
            DomainError::NotFound(msg) => HttpResponse::NotFound().json(ApiError {
                code: "NOT_FOUND".into(),
                message: msg.clone(),
            }),
            DomainError::Conflict(msg) => HttpResponse::Conflict().json(ApiError {
                code: "CONFLICT".into(),
                message: msg.clone(),
            }),
            DomainError::Validation(msg) => HttpResponse::BadRequest().json(ApiError {
                code: "VALIDATION_ERROR".into(),
                message: msg.clone(),
            }),
            DomainError::Infrastructure(e) => {
                tracing::error!(err = %e, "Infrastructure error");
                HttpResponse::InternalServerError().json(ApiError {
                    code: "INTERNAL_ERROR".into(),
                    message: "Internal server error".into(),
                })
            }
        }
    }
}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self { AppError(e) }
}
