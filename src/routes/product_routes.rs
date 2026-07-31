use actix_web::web;

use crate::handlers::product_handler::{
    create,
    find_all,
    find_by_id,
    update,
    delete,
};


pub fn product_routes(

    cfg: &mut web::ServiceConfig,

) {

    cfg.service(

        web::scope("/products")

            // ================================================
            // CREATE
            // POST /products
            // ================================================

            .route(
                "",
                web::post().to(create)
            )


            // ================================================
            // GET ALL
            // GET /products
            // ================================================

            .route(
                "",
                web::get().to(find_all)
            )


            // ================================================
            // GET ONE
            // GET /products/{id}
            // ================================================

            .route(
                "/{id}",
                web::get().to(find_by_id)
            )


            // ================================================
            // UPDATE
            // PUT /products/{id}
            // ================================================

            .route(
                "/{id}",
                web::put().to(update)
            )


            // ================================================
            // DELETE
            // DELETE /products/{id}
            // ================================================

            .route(
                "/{id}",
                web::delete().to(delete)
            )
    );
}