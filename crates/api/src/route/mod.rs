use actix_web::web;
use crate::handler::{health, user};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(health::health).service(
        web::scope("/api/v1")
            .service(user::create_user)
            .service(user::list_users)
            .service(user::get_user)
            .service(user::delete_user),
    );
}
