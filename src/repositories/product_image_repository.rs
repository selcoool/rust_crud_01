use sqlx::MySqlPool;

use crate::models::product_image::ProductImage;


// ============================================================
// ADD IMAGE
// ============================================================

pub async fn add_image(

    db: &MySqlPool,

    product_id: &str,

    image_path: &str,

) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        INSERT INTO product_images
        (
            product_id,
            image_path
        )
        VALUES (?, ?)
        "#
    )

    .bind(product_id)

    .bind(image_path)

    .execute(db)

    .await?;


    Ok(())
}


// ============================================================
// GET ALL IMAGES OF PRODUCT
// ============================================================

pub async fn find_by_product_id(

    db: &MySqlPool,

    product_id: &str,

) -> Result<Vec<ProductImage>, sqlx::Error> {

    let images =

        sqlx::query_as::<_, ProductImage>(
            r#"
            SELECT
                id,
                product_id,
                image_path

            FROM product_images

            WHERE product_id = ?

            ORDER BY id ASC
            "#
        )

        .bind(product_id)

        .fetch_all(db)

        .await?;


    Ok(images)
}


// ============================================================
// DELETE ALL IMAGES
// ============================================================

pub async fn delete_by_product_id(

    db: &MySqlPool,

    product_id: &str,

) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        DELETE FROM product_images

        WHERE product_id = ?
        "#
    )

    .bind(product_id)

    .execute(db)

    .await?;


    Ok(())
}