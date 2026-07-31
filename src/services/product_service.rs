use sqlx::MySqlPool;

use crate::models::product::{
    ProductResponse,
};

use crate::repositories::{
    product_repository,
    product_image_repository,
};


// ============================================================
// CREATE
// ============================================================

pub async fn create(

    db: &MySqlPool,

    id: &str,

    product_name: &str,

    product_price: f64,

    image_paths: &[String],

) -> Result<(), sqlx::Error> {

    // ========================================================
    // TRANSACTION
    // ========================================================

    let mut tx =
        db.begin().await?;


    // ========================================================
    // INSERT PRODUCT
    // ========================================================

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

    .execute(&mut *tx)

    .await?;


    // ========================================================
    // INSERT MULTIPLE IMAGES
    // ========================================================

    for image_path in image_paths {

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

        .bind(id)

        .bind(image_path)

        .execute(&mut *tx)

        .await?;
    }


    // ========================================================
    // COMMIT
    // ========================================================

    tx.commit().await?;


    Ok(())
}


// ============================================================
// GET ALL
// ============================================================

pub async fn find_all(

    db: &MySqlPool,

) -> Result<Vec<ProductResponse>, sqlx::Error> {

    let products =

        product_repository::find_all(
            db
        )
        .await?;


    let mut result =
        Vec::new();


    for product in products {

        let images =

            product_image_repository
                ::find_by_product_id(

                    db,

                    &product.id,

                )
                .await?;


        result.push(
            ProductResponse {

                id:
                    product.id,

                product_name:
                    product.product_name,

                product_price:
                    product.product_price,

                images,
            }
        );
    }


    Ok(result)
}


// ============================================================
// GET ONE
// ============================================================

pub async fn find_by_id(

    db: &MySqlPool,

    id: &str,

) -> Result<
    Option<ProductResponse>,
    sqlx::Error
> {

    let product =

        product_repository::find_by_id(

            db,

            id,

        )
        .await?;


    let product =

        match product {

            Some(product) =>
                product,

            None =>
                return Ok(None),
        };


    let images =

        product_image_repository
            ::find_by_product_id(

                db,

                &product.id,

            )
            .await?;


    Ok(
        Some(
            ProductResponse {

                id:
                    product.id,

                product_name:
                    product.product_name,

                product_price:
                    product.product_price,

                images,
            }
        )
    )
}


// ============================================================
// UPDATE
// ============================================================
//
// image_paths = None
//     → giữ ảnh cũ
//
// image_paths = Some(...)
//     → xóa ảnh cũ
//     → thêm toàn bộ ảnh mới
//
// ============================================================

pub async fn update(

    db: &MySqlPool,

    id: &str,

    product_name: &str,

    product_price: f64,

    image_paths: Option<&[String]>,

) -> Result<(), sqlx::Error> {

    let mut tx =
        db.begin().await?;


    // ========================================================
    // UPDATE PRODUCT
    // ========================================================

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

    .execute(&mut *tx)

    .await?;


    // ========================================================
    // CÓ IMAGE MỚI
    // ========================================================

    if let Some(image_paths) =
        image_paths
    {

        // ====================================================
        // DELETE OLD IMAGES FROM DATABASE
        // ====================================================

        sqlx::query(
            r#"
            DELETE FROM product_images

            WHERE product_id = ?
            "#
        )

        .bind(id)

        .execute(&mut *tx)

        .await?;


        // ====================================================
        // INSERT NEW IMAGES
        // ====================================================

        for image_path in image_paths {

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

            .bind(id)

            .bind(image_path)

            .execute(&mut *tx)

            .await?;
        }
    }


    // ========================================================
    // COMMIT
    // ========================================================

    tx.commit().await?;


    Ok(())
}


// ============================================================
// DELETE
// ============================================================

pub async fn delete(

    db: &MySqlPool,

    id: &str,

) -> Result<(), sqlx::Error> {

    product_repository::delete(

        db,

        id,

    )
    .await?;


    Ok(())
}