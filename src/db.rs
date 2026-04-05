use sqlx::MySqlPool;

pub async fn connect_db() -> MySqlPool {
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    MySqlPool::connect(&db_url).await.expect("DB connection failed")
}