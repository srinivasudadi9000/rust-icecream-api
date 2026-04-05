use serde::Serialize;

#[derive(Serialize)]
pub struct User {
    pub user_id: i32,
    pub username: String,
    pub mobile: String,
}