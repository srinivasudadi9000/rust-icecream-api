use actix_web::{App, HttpServer, web};
use sqlx::MySqlPool;

mod db;
mod routes;
mod handlers;
mod models;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").unwrap();
    let pool = MySqlPool::connect(&db_url).await.unwrap();

    let port = std::env::var("PORT").unwrap_or("8080".to_string());

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::user_routes::config)
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}