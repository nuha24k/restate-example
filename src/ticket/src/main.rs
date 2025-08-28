mod auxiliary;
mod dtos;
mod handlers;
mod models;
mod objects;
mod repositories;
mod services;

use restate_sdk::prelude::HttpServer as RestateServer;
use restate_sdk::prelude::*;
use tokio::join;

use objects::{cart_object::CartObject, ticket_object::TicketObject};
use services::checkout_service::CheckoutService;

// pakai service manual
use actix_web::{web, App, HttpServer as ActixServer};
use surrealdb::engine::remote::ws::Ws;
use surrealdb::Surreal;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    // --- koneksi ke SurrealDB ---
    let db = Surreal::new::<Ws>("localhost:8000")
        .await
        .expect("Failed to connect SurrealDB");
    db.signin(surrealdb::opt::auth::Root {
        username: "root",
        password: "root",
    })
    .await
    .expect("Signin failed");
    db.use_ns("test")
        .use_db("test")
        .await
        .expect("NS/DB failed");

    let db_data = web::Data::new(db);

    // --- Restate server ---
    let restate_server = async {
        RestateServer::new(
            Endpoint::builder()
                .bind(objects::cart_object::CartObjectImpl.serve())
                .bind(services::checkout_service::CheckoutServiceImpl.serve())
                .bind(objects::ticket_object::TicketObjectImpl.serve())
                .build(),
        )
        .listen_and_serve("0.0.0.0:9080".parse().unwrap())
        .await;
    };

    // --- Actix server (manual DB service) ---
    let actix_server = async {
        ActixServer::new(move || {
            App::new()
                .app_data(db_data.clone())
                .service(handlers::checkout_handler::checkout_handler)
                .service(handlers::checkout_handler::cancel_checkout_handler)
                .service(handlers::cart_handler::clear_cart_handler)
                .service(handlers::ticket_handler::create_ticket_handler)
        })
        .bind(("0.0.0.0", 9090))?
        .run()
        .await
    };

    // jalanin keduanya barengan
    let (_r1, r2) = join!(restate_server, actix_server);
    r2
}
