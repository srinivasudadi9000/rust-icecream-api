use actix_web::{HttpResponse, Responder, web};
use sqlx::MySqlPool;

pub async fn get_products(pool: web::Data<MySqlPool>) -> impl Responder {
    let result = sqlx::query!(
        "SELECT product_id, product_name, mrp, offer_price FROM products"
    )
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(data) => HttpResponse::Ok().json(data),
        Err(err) => HttpResponse::InternalServerError().body(err.to_string()),
    }
}
