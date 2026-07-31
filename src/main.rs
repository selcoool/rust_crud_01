

pub mod config {
   pub mod db;
}



pub mod models {
  pub mod product;
  pub mod product_image;
}


pub mod repositories {
   pub mod product_repository;
   pub mod product_image_repository;
}



pub mod services {
   pub mod product_service;
}


pub mod handlers {
  pub mod product_handler;
}


pub mod routes {
  pub mod product_routes;
}
// mod config;
// mod models;
// mod repositories;
// mod services;
// mod handlers;
// mod routes;

use std::fs;

use actix_files::Files;

use actix_web::{
    web,
    App,
    HttpServer,
};

use config::db::connect_db;

use routes::product_routes::product_routes;


#[actix_web::main]
async fn main() -> std::io::Result<()> {

    // =====================================================
    // TẠO FOLDER UPLOADS
    // =====================================================

    fs::create_dir_all("./uploads")?;


    // =====================================================
    // CONNECT DATABASE
    // =====================================================

    let db = connect_db().await;


    println!(
        "Server running at http://127.0.0.1:8080"
    );


    // =====================================================
    // HTTP SERVER
    // =====================================================

    HttpServer::new(move || {

        App::new()

            // =============================================
            // MYSQL POOL
            // =============================================

            .app_data(
                web::Data::new(
                    db.clone()
                )
            )


            // =============================================
            // API
            // =============================================

            .configure(
                product_routes
            )


            // =============================================
            // STATIC FILE
            // =============================================

            .service(
                Files::new(
                    "/uploads",
                    "./uploads"
                )
            )
    })

    .bind(
        ("127.0.0.1", 8080)
    )?

    .run()

    .await
}