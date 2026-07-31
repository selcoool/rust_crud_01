use serde::Serialize;

use crate::models::product_image::ProductImage;


// ============================================================
// PRODUCT
// ============================================================

#[derive(
    Debug,
    Clone,
    Serialize,
    sqlx::FromRow
)]
pub struct Product {

    pub id: String,

    pub product_name: String,

    pub product_price: f64,
}


// ============================================================
// PRODUCT RESPONSE
// ============================================================

#[derive(
    Debug,
    Serialize
)]
pub struct ProductResponse {

    pub id: String,

    pub product_name: String,

    pub product_price: f64,

    pub images: Vec<ProductImage>,
}