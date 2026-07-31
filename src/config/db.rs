
use sqlx::{
    mysql::MySqlPoolOptions,
    MySqlPool
};

pub async fn connect_db()->MySqlPool{
    dotenvy::dotenv().ok();
    let database_url: String = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL not found");

    MySqlPoolOptions::new()
      .max_connections(5)
      .connect(&database_url)
      .await
      .expect("Cannot connect DB")
}





// use sqlx::{
//     mysql::MySqlPoolOptions,
//     MySqlPool,
// };


// pub async fn connect_db() -> MySqlPool {

//     // =====================================================
//     // LOAD .env
//     // =====================================================

//     dotenvy::dotenv().ok();


//     // =====================================================
//     // DATABASE URL
//     // =====================================================

//     let database_url =
//         std::env::var(
//             "DATABASE_URL"
//         )
//         .expect(
//             "DATABASE_URL not found"
//         );


//     println!(
//         "Connecting to database..."
//     );


//     // =====================================================
//     // CREATE POOL
//     // =====================================================

//     let pool =
//         MySqlPoolOptions::new()

//             .max_connections(10)

//             .connect(
//                 &database_url
//             )

//             .await

//             .expect(
//                 "Cannot connect database"
//             );


//     println!(
//         "Database connected!"
//     );


//     pool
// }