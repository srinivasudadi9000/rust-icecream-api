use serde::Serialize;

#[derive(Serialize)]
pub struct Product {
    pub product_id: i32,
    pub product_name: String,
    pub mrp: f64,
    pub offer_price: f64,
}
