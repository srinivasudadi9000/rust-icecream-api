use actix_web::{App, HttpServer, web};
use sqlx::MySqlPool;

mod db;
mod routes {
    pub mod product_routes;
}
mod handlers {
    pub mod product_handler;
}
mod models {
    pub mod product_model;
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").unwrap();
    let pool = MySqlPool::connect(&db_url).await.unwrap();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(routes::product_routes::config)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
