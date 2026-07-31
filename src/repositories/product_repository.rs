use sqlx::MySqlPool;

use crate::models::product::Product;


// ============================================================
// CREATE
// ============================================================

pub async fn create(

    db: &MySqlPool,

    id: &str,

    product_name: &str,

    product_price: f64,

) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        INSERT INTO products
        (
            id,
            product_name,
            product_price
        )
        VALUES (?, ?, ?)
        "#
    )

    .bind(id)

    .bind(product_name)

    .bind(product_price)

    .execute(db)

    .await?;


    Ok(())
}


// ============================================================
// GET ALL
// ============================================================

pub async fn find_all(

    db: &MySqlPool,

) -> Result<Vec<Product>, sqlx::Error> {

    let products =

        sqlx::query_as::<_, Product>(
            r#"
            SELECT
                id,
                product_name,
                product_price

            FROM products

            ORDER BY created_at DESC
            "#
        )

        .fetch_all(db)

        .await?;


    Ok(products)
}


// ============================================================
// GET ONE
// ============================================================

pub async fn find_by_id(

    db: &MySqlPool,

    id: &str,

) -> Result<Option<Product>, sqlx::Error> {

    let product =

        sqlx::query_as::<_, Product>(
            r#"
            SELECT
                id,
                product_name,
                product_price

            FROM products

            WHERE id = ?
            "#
        )

        .bind(id)

        .fetch_optional(db)

        .await?;


    Ok(product)
}


// ============================================================
// UPDATE
// ============================================================

pub async fn update(

    db: &MySqlPool,

    id: &str,

    product_name: &str,

    product_price: f64,

) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        UPDATE products

        SET
            product_name = ?,
            product_price = ?,
            updated_at = CURRENT_TIMESTAMP

        WHERE id = ?
        "#
    )

    .bind(product_name)

    .bind(product_price)

    .bind(id)

    .execute(db)

    .await?;


    Ok(())
}


// ============================================================
// DELETE
// ============================================================

pub async fn delete(

    db: &MySqlPool,

    id: &str,

) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        DELETE FROM products

        WHERE id = ?
        "#
    )

    .bind(id)

    .execute(db)

    .await?;


    Ok(())
}