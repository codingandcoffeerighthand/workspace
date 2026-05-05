use std::sync::Arc;
use uuid::Uuid;
use tracing::{info, instrument};

use domain::{
    entity::user::User,
    error::DomainError,
    repository::user_repository::UserRepository,
};
use crate::command::create_user::{CreateUserCommand, CreateUserResult};

pub struct UserService {
    repo: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(repo: Arc<dyn UserRepository>) -> Self {
        Self { repo }
    }

    #[instrument(skip(self), fields(email = %cmd.email))]
    pub async fn create_user(&self, cmd: CreateUserCommand) -> Result<CreateUserResult, DomainError> {
        let user = User::new(cmd.name, cmd.email);
        let id = user.id;
        self.repo.save(&user).await?;
        info!(user_id = %id, "User created");
        Ok(CreateUserResult { id })
    }

    #[instrument(skip(self))]
    pub async fn get_user(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        self.repo.find_by_id(id).await
    }

    #[instrument(skip(self))]
    pub async fn list_users(&self) -> Result<Vec<User>, DomainError> {
        self.repo.find_all().await
    }

    #[instrument(skip(self))]
    pub async fn delete_user(&self, id: Uuid) -> Result<bool, DomainError> {
        self.repo.delete(id).await
    }
}
