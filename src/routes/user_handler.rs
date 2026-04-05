use actix_web::web;
use crate::handlers::user_handler::get_users;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/users", web::get().to(get_users));
}