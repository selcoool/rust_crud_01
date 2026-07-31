use serde::Serialize;


#[derive(
    Debug,
    Clone,
    Serialize,
    sqlx::FromRow
)]
pub struct ProductImage {

    pub id: u64,

    pub product_id: String,

    pub image_path: String,
}