use actix_web::web;
use crate::handlers::product_handler::get_products;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/products", web::get().to(get_products));
}
