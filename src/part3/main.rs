mod db;
mod models;
mod cart_object;
mod checkout_service;
mod ticket_object;

use restate_sdk::prelude::*;

// import trait names juga (macro generates serve() via trait)
use cart_object::{CartObjectImpl, CartObject};
use checkout_service::{CheckoutServiceImpl, CheckoutService};
use ticket_object::{TicketObjectImpl, TicketObject};

#[path="../auxiliary/mod.rs"]
mod auxiliary;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    println!("Starting Restate services on 0.0.0.0:9080...");

    HttpServer::new(
        Endpoint::builder()
            .bind(CartObjectImpl.serve())
            .bind(CheckoutServiceImpl.serve())
            .bind(TicketObjectImpl.serve())
            .build(),
    )
    .listen_and_serve("0.0.0.0:9080".parse().unwrap())
    .await;
}
