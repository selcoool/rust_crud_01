use actix_multipart::{
    Field,
    Multipart,
};

use actix_web::{
    web,
    HttpResponse,
    Responder,
};

use futures_util::StreamExt;

use serde_json::json;

use sqlx::MySqlPool;

use std::path::Path;

use tokio::io::AsyncWriteExt;

use crate::services::product_service;


// ============================================================
// SAVE IMAGE
// ============================================================

async fn save_image(

    mut field: Field,

) -> Result<String, String> {

    // ========================================================
    // ORIGINAL FILE NAME
    // ========================================================

    let original_filename =

        field
            .content_disposition()
            .and_then(
                |cd|
                    cd.get_filename()
            )
            .unwrap_or("image.jpg");


    // ========================================================
    // SANITIZE
    // ========================================================

    let original_filename =

        sanitize_filename::sanitize(
            original_filename
        );


    // ========================================================
    // UNIQUE FILE NAME
    // ========================================================

    let filepath =

        get_unique_filename(
            &original_filename
        )
        .await;


    println!(
        "Saving image: {}",
        filepath
    );


    // ========================================================
    // CREATE FILE
    // ========================================================

    let mut file =

        tokio::fs::File::create(
            &filepath
        )
        .await

        .map_err(
            |error|
                error.to_string()
        )?;


    // ========================================================
    // READ MULTIPART CHUNKS
    // ========================================================

    while let Some(chunk) =
        field.next().await
    {

        let chunk =

            chunk

                .map_err(
                    |error|
                        error.to_string()
                )?;


        file.write_all(
            &chunk
        )
        .await

        .map_err(
            |error|
                error.to_string()
        )?;
    }


    // ========================================================
    // RETURN PATH
    // ========================================================

    Ok(filepath)
}


// ============================================================
// GET UNIQUE FILENAME
// ============================================================
//
// abc.jpg
// abc_1.jpg
// abc_2.jpg
// abc_3.jpg
//
// Không ghi đè file cũ.
//
// ============================================================

async fn get_unique_filename(

    original_filename: &str,

) -> String {

    let path =
        Path::new(
            original_filename
        );


    // ========================================================
    // STEM
    // ========================================================

    let stem =

        path.file_stem()

            .and_then(
                |value|
                    value.to_str()
            )

            .unwrap_or("image");


    // ========================================================
    // EXTENSION
    // ========================================================

    let extension =

        path.extension()

            .and_then(
                |value|
                    value.to_str()
            );


    // ========================================================
    // ORIGINAL
    // ========================================================

    let original_path =

        format!(
            "uploads/{}",
            original_filename
        );


    // ========================================================
    // NOT EXIST
    // ========================================================

    if !tokio::fs::try_exists(
        &original_path
    )
    .await
    .unwrap_or(false)
    {
        return original_path;
    }


    // ========================================================
    // FIND UNIQUE
    // ========================================================

    let mut number =
        1;


    loop {

        let filename =

            match extension {

                Some(ext) => {

                    format!(
                        "{}_{}.{}",
                        stem,
                        number,
                        ext
                    )
                }

                None => {

                    format!(
                        "{}_{}",
                        stem,
                        number
                    )
                }
            };


        let filepath =

            format!(
                "uploads/{}",
                filename
            );


        if !tokio::fs::try_exists(
            &filepath
        )
        .await
        .unwrap_or(false)
        {
            return filepath;
        }


        number += 1;
    }
}


// ============================================================
// READ TEXT FIELD
// ============================================================

async fn read_text_field(

    mut field: Field,

) -> Result<String, String> {

    let mut value =
        String::new();


    while let Some(chunk) =
        field.next().await
    {

        let chunk =

            chunk

                .map_err(
                    |error|
                        error.to_string()
                )?;


        value.push_str(
            &String::from_utf8_lossy(
                &chunk
            )
        );
    }


    Ok(
        value
            .trim()
            .to_string()
    )
}


// ============================================================
// DELETE FILE
// ============================================================

async fn delete_file(

    path: &str,

) {

    if let Err(error) =
        tokio::fs::remove_file(
            path
        )
        .await
    {

        eprintln!(
            "Cannot delete file {}: {}",
            path,
            error
        );
    }
}


// ============================================================
// CREATE
// ============================================================
//
// POST /products
//
// multipart:
//
// product_name = text
// product_price = text
// image = file
// image = file
// image = file
//
// ============================================================

pub async fn create(

    db: web::Data<MySqlPool>,

    mut payload: Multipart,

) -> impl Responder {

    let mut product_name =
        String::new();


    let mut product_price =
        0.0_f64;


    // ========================================================
    // MULTIPLE IMAGES
    // ========================================================

    let mut image_paths:
        Vec<String> =
            Vec::new();


    // ========================================================
    // READ MULTIPART
    // ========================================================

    while let Some(item) =
        payload.next().await
    {

        let field =

            match item {

                Ok(field) =>
                    field,

                Err(error) => {

                    eprintln!(
                        "Multipart error: {:?}",
                        error
                    );


                    // Cleanup
                    for path in
                        &image_paths
                    {

                        delete_file(
                            path
                        )
                        .await;
                    }


                    return HttpResponse::BadRequest()
                        .json(json!({
                            "message":
                                "Invalid multipart data"
                        }));
                }
            };


        // ====================================================
        // FIELD NAME
        // ====================================================

        let field_name =

            match field
                .content_disposition()
                .and_then(
                    |cd|
                        cd.get_name()
                )
            {

                Some(name) =>
                    name.to_string(),

                None =>
                    continue,
            };


        // ====================================================
        // PRODUCT NAME
        // ====================================================

        if field_name ==
            "product_name"
        {

            match read_text_field(
                field
            )
            .await {

                Ok(value) => {

                    product_name =
                        value;
                }


                Err(error) => {

                    eprintln!(
                        "Product name error: {}",
                        error
                    );


                    for path in
                        &image_paths
                    {

                        delete_file(
                            path
                        )
                        .await;
                    }


                    return HttpResponse::BadRequest()
                        .json(json!({
                            "message":
                                "Invalid product_name"
                        }));
                }
            }
        }


        // ====================================================
        // PRODUCT PRICE
        // ====================================================

        else if field_name ==
            "product_price"
        {

            let value =

                match read_text_field(
                    field
                )
                .await {

                    Ok(value) =>
                        value,

                    Err(_) => {

                        for path in
                            &image_paths
                        {

                            delete_file(
                                path
                            )
                            .await;
                        }


                        return HttpResponse::BadRequest()
                            .json(json!({
                                "message":
                                    "Invalid product_price"
                            }));
                    }
                };


            product_price =

                match value.parse::<f64>() {

                    Ok(value) =>
                        value,

                    Err(_) => {

                        for path in
                            &image_paths
                        {

                            delete_file(
                                path
                            )
                            .await;
                        }


                        return HttpResponse::BadRequest()
                            .json(json!({
                                "message":
                                    "product_price must be number"
                            }));
                    }
                };
        }


        // ====================================================
        // IMAGE
        // ====================================================

        else if field_name ==
            "image"
        {

            match save_image(
                field
            )
            .await {

                Ok(path) => {

                    // ========================================
                    // QUAN TRỌNG
                    // ========================================

                    image_paths.push(
                        path
                    );
                }


                Err(error) => {

                    eprintln!(
                        "Save image error: {}",
                        error
                    );


                    for path in
                        &image_paths
                    {

                        delete_file(
                            path
                        )
                        .await;
                    }


                    return HttpResponse::InternalServerError()
                        .json(json!({
                            "message":
                                "Cannot save image"
                        }));
                }
            }
        }
    }


    // ========================================================
    // VALIDATE NAME
    // ========================================================

    if product_name.is_empty() {

        for path in
            &image_paths
        {

            delete_file(
                path
            )
            .await;
        }


        return HttpResponse::BadRequest()
            .json(json!({
                "message":
                    "product_name is required"
            }));
    }


    // ========================================================
    // VALIDATE PRICE
    // ========================================================

    if product_price < 0.0 {

        for path in
            &image_paths
        {

            delete_file(
                path
            )
            .await;
        }


        return HttpResponse::BadRequest()
            .json(json!({
                "message":
                    "product_price cannot be negative"
            }));
    }


    // ========================================================
    // UUID
    // ========================================================

    let id =

        uuid::Uuid::new_v4()
            .to_string();


    // ========================================================
    // CREATE DATABASE
    // ========================================================

    match product_service::create(

        db.get_ref(),

        &id,

        &product_name,

        product_price,

        &image_paths,

    )
    .await {

        Ok(_) => {

            HttpResponse::Created()
                .json(json!({

                    "message":
                        "Product created successfully",

                    "id":
                        id,

                    "product_name":
                        product_name,

                    "product_price":
                        product_price,

                    "images":
                        image_paths

                }))
        }


        Err(error) => {

            eprintln!(
                "Database error: {:?}",
                error
            );


            // =================================================
            // DB ERROR
            // DELETE ALL UPLOADED FILES
            // =================================================

            for path in
                &image_paths
            {

                delete_file(
                    path
                )
                .await;
            }


            HttpResponse::InternalServerError()
                .json(json!({
                    "message":
                        "Database error"
                }))
        }
    }
}


// ============================================================
// GET ALL
// ============================================================
//
// GET /products
//
// ============================================================

pub async fn find_all(

    db: web::Data<MySqlPool>,

) -> impl Responder {

    match product_service::find_all(
        db.get_ref()
    )
    .await {

        Ok(products) => {

            HttpResponse::Ok()
                .json(products)
        }


        Err(error) => {

            eprintln!(
                "Database error: {:?}",
                error
            );


            HttpResponse::InternalServerError()
                .json(json!({
                    "message":
                        "Database error"
                }))
        }
    }
}


// ============================================================
// GET ONE
// ============================================================
//
// GET /products/{id}
//
// ============================================================

pub async fn find_by_id(

    db: web::Data<MySqlPool>,

    id: web::Path<String>,

) -> impl Responder {

    let id =
        id.into_inner();


    match product_service::find_by_id(

        db.get_ref(),

        &id,

    )
    .await {

        Ok(Some(product)) => {

            HttpResponse::Ok()
                .json(product)
        }


        Ok(None) => {

            HttpResponse::NotFound()
                .json(json!({
                    "message":
                        "Product not found"
                }))
        }


        Err(error) => {

            eprintln!(
                "Database error: {:?}",
                error
            );


            HttpResponse::InternalServerError()
                .json(json!({
                    "message":
                        "Database error"
                }))
        }
    }
}


// ============================================================
// UPDATE
// ============================================================
//
// PUT /products/{id}
//
// Không gửi image:
//     giữ ảnh cũ
//
// Gửi image:
//     xóa toàn bộ ảnh cũ
//     lưu toàn bộ ảnh mới
//
// ============================================================

pub async fn update(

    db: web::Data<MySqlPool>,

    id: web::Path<String>,

    mut payload: Multipart,

) -> impl Responder {

    let id =
        id.into_inner();


    // ========================================================
    // GET OLD PRODUCT
    // ========================================================

    let old_product =

        match product_service::find_by_id(

            db.get_ref(),

            &id,

        )
        .await {

            Ok(Some(product)) =>
                product,


            Ok(None) => {

                return HttpResponse::NotFound()
                    .json(json!({
                        "message":
                            "Product not found"
                    }));
            }


            Err(error) => {

                eprintln!(
                    "Database error: {:?}",
                    error
                );


                return HttpResponse::InternalServerError()
                    .json(json!({
                        "message":
                            "Database error"
                    }));
            }
        };


    // ========================================================
    // DEFAULT OLD DATA
    // ========================================================

    let mut product_name =

        old_product
            .product_name
            .clone();


    let mut product_price =

        old_product
            .product_price;


    // ========================================================
    // NEW IMAGES
    // ========================================================

    let mut new_image_paths:
        Vec<String> =
            Vec::new();


    // ========================================================
    // CHECK IMAGE FIELD
    // ========================================================

    let mut has_image_field =
        false;


    // ========================================================
    // READ MULTIPART
    // ========================================================

    while let Some(item) =
        payload.next().await
    {

        let field =

            match item {

                Ok(field) =>
                    field,

                Err(_) => {

                    for path in
                        &new_image_paths
                    {

                        delete_file(
                            path
                        )
                        .await;
                    }


                    return HttpResponse::BadRequest()
                        .json(json!({
                            "message":
                                "Invalid multipart data"
                        }));
                }
            };


        // ====================================================
        // FIELD NAME
        // ====================================================

        let field_name =

            match field
                .content_disposition()
                .and_then(
                    |cd|
                        cd.get_name()
                )
            {

                Some(name) =>
                    name.to_string(),

                None =>
                    continue,
            };


        // ====================================================
        // PRODUCT NAME
        // ====================================================

        if field_name ==
            "product_name"
        {

            match read_text_field(
                field
            )
            .await {

                Ok(value) => {

                    if !value.is_empty() {

                        product_name =
                            value;
                    }
                }


                Err(_) => {

                    return HttpResponse::BadRequest()
                        .json(json!({
                            "message":
                                "Invalid product_name"
                        }));
                }
            }
        }


        // ====================================================
        // PRODUCT PRICE
        // ====================================================

        else if field_name ==
            "product_price"
        {

            let value =

                match read_text_field(
                    field
                )
                .await {

                    Ok(value) =>
                        value,

                    Err(_) => {

                        return HttpResponse::BadRequest()
                            .json(json!({
                                "message":
                                    "Invalid product_price"
                            }));
                    }
                };


            product_price =

                match value.parse::<f64>() {

                    Ok(value) =>
                        value,

                    Err(_) => {

                        return HttpResponse::BadRequest()
                            .json(json!({
                                "message":
                                    "product_price must be number"
                            }));
                    }
                };
        }


        // ====================================================
        // IMAGE
        // ====================================================

        else if field_name ==
            "image"
        {

            has_image_field =
                true;


            match save_image(
                field
            )
            .await {

                Ok(path) => {

                    new_image_paths.push(
                        path
                    );
                }


                Err(error) => {

                    eprintln!(
                        "Save image error: {}",
                        error
                    );


                    for path in
                        &new_image_paths
                    {

                        delete_file(
                            path
                        )
                        .await;
                    }


                    return HttpResponse::InternalServerError()
                        .json(json!({
                            "message":
                                "Cannot save image"
                        }));
                }
            }
        }
    }


    // ========================================================
    // VALIDATE PRICE
    // ========================================================

    if product_price < 0.0 {

        for path in
            &new_image_paths
        {

            delete_file(
                path
            )
            .await;
        }


        return HttpResponse::BadRequest()
            .json(json!({
                "message":
                    "product_price cannot be negative"
            }));
    }


    // ========================================================
    // IMAGE PARAMETER
    // ========================================================

    let image_paths =

        if has_image_field {

            Some(
                new_image_paths.as_slice()
            )

        } else {

            None
        };


    // ========================================================
    // UPDATE DATABASE
    // ========================================================

    match product_service::update(

        db.get_ref(),

        &id,

        &product_name,

        product_price,

        image_paths,

    )
    .await {

        Ok(_) => {

            // =================================================
            // DB OK
            //
            // Nếu có image mới:
            // xóa file image cũ
            // =================================================

            if has_image_field {

                for old_image in
                    &old_product.images
                {

                    delete_file(
                        &old_image.image_path
                    )
                    .await;
                }
            }


            // =================================================
            // RESPONSE
            // =================================================

            let response_images =

                if has_image_field {

                    new_image_paths

                } else {

                    old_product
                        .images
                        .iter()
                        .map(
                            |image|
                                image.image_path
                                .clone()
                        )
                        .collect()
                };


            HttpResponse::Ok()
                .json(json!({

                    "message":
                        "Product updated successfully",

                    "id":
                        id,

                    "product_name":
                        product_name,

                    "product_price":
                        product_price,

                    "images":
                        response_images

                }))
        }


        Err(error) => {

            eprintln!(
                "Database error: {:?}",
                error
            );


            // =================================================
            // DB ERROR
            // XÓA IMAGE MỚI
            // =================================================

            for path in
                &new_image_paths
            {

                delete_file(
                    path
                )
                .await;
            }


            HttpResponse::InternalServerError()
                .json(json!({
                    "message":
                        "Database error"
                }))
        }
    }
}


// ============================================================
// DELETE
// ============================================================
//
// DELETE /products/{id}
//
// ============================================================

pub async fn delete(

    db: web::Data<MySqlPool>,

    id: web::Path<String>,

) -> impl Responder {

    let id =
        id.into_inner();


    // ========================================================
    // GET PRODUCT + IMAGES
    // ========================================================

    let product =

        match product_service::find_by_id(

            db.get_ref(),

            &id,

        )
        .await {

            Ok(Some(product)) =>
                product,


            Ok(None) => {

                return HttpResponse::NotFound()
                    .json(json!({
                        "message":
                            "Product not found"
                    }));
            }


            Err(error) => {

                eprintln!(
                    "Database error: {:?}",
                    error
                );


                return HttpResponse::InternalServerError()
                    .json(json!({
                        "message":
                            "Database error"
                    }));
            }
        };


    // ========================================================
    // DELETE DATABASE
    // ========================================================

    match product_service::delete(

        db.get_ref(),

        &id,

    )
    .await {

        Ok(_) => {

            // =================================================
            // DELETE ALL IMAGE FILES
            // =================================================

            for image in
                product.images
            {

                delete_file(
                    &image.image_path
                )
                .await;
            }


            HttpResponse::Ok()
                .json(json!({
                    "message":
                        "Product deleted successfully"
                }))
        }


        Err(error) => {

            eprintln!(
                "Database error: {:?}",
                error
            );


            HttpResponse::InternalServerError()
                .json(json!({
                    "message":
                        "Database error"
                }))
        }
    }
}