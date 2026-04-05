use sqlx::MySqlPool;

pub async fn connect_db() -> MySqlPool {
    let db_url = std::env::var("DATABASE_URL").unwrap();
    MySqlPool::connect(&db_url).await.unwrap()
}
