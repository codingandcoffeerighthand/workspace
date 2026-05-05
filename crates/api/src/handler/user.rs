use actix_web::{delete, get, post, web, HttpResponse};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use application::command::create_user::CreateUserCommand;
use domain::error::DomainError;
use crate::{app_state::AppState, error::AppError};

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name:  String,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct IdResponse {
    pub id: Uuid,
}

#[post("/users")]
pub async fn create_user(
    state: web::Data<AppState>,
    body: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, AppError> {
    let result = state
        .user_service
        .create_user(CreateUserCommand {
            name:  body.name.clone(),
            email: body.email.clone(),
        })
        .await?;
    Ok(HttpResponse::Created().json(result))
}

#[get("/users")]
pub async fn list_users(state: web::Data<AppState>) -> Result<HttpResponse, AppError> {
    let users = state.user_service.list_users().await?;
    Ok(HttpResponse::Ok().json(users))
}

#[get("/users/{id}")]
pub async fn get_user(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    match state.user_service.get_user(id).await? {
        Some(u) => Ok(HttpResponse::Ok().json(u)),
        None => Err(AppError(DomainError::NotFound(format!("user {id}")))),
    }
}

#[delete("/users/{id}")]
pub async fn delete_user(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    if state.user_service.delete_user(id).await? {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(AppError(DomainError::NotFound(format!("user {id}"))))
    }
}
