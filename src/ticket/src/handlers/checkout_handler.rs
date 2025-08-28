use actix_web::{post, web, Error};
use surrealdb::engine::remote::ws::Client;
use surrealdb::Surreal;

use crate::dtos::checkout_request::CheckoutRequest;
use crate::models::cart_struct::Cart;
use crate::services::checkout_service_db::CheckoutServiceDb;

#[post("/checkout_db")]
pub async fn checkout_handler(
    req: web::Json<CheckoutRequest>,
    db: web::Data<Surreal<Client>>,
) -> Result<web::Json<Cart>, Error> {
    let result = CheckoutServiceDb::handle_checkout(db.get_ref(), req.into_inner()).await;
    match result {
        Ok(cart) => Ok(web::Json(cart)),
        Err(e) => {
            eprintln!("Checkout error: {}", e);
            Err(actix_web::error::ErrorInternalServerError(e.to_string()))
        }
    }
}

#[post("/cancel_checkout")]
pub async fn cancel_checkout_handler(
    req: web::Json<Cart>,
    db: web::Data<Surreal<Client>>,
) -> Result<String, Error> {
    match CheckoutServiceDb::cancel_checkout(db.get_ref(), &req.into_inner()).await {
        Ok(_) => Ok("Checkout cancelled, tickets released".to_string()),
        Err(e) => Err(actix_web::error::ErrorInternalServerError(e.to_string())),
    }
}
