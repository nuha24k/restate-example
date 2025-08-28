use actix_web::{post, web, Error};
use surrealdb::engine::remote::ws::Client;
use surrealdb::Surreal;

#[post("/clear_cart/{cart_id}")]
pub async fn clear_cart_handler(
    path: web::Path<String>,
    db: web::Data<Surreal<Client>>,
) -> Result<String, Error> {
    let cart_id = path.into_inner();
    match crate::repositories::cart_repo::clear_cart(db.get_ref(), &cart_id).await {
        Ok(_) => Ok(format!("Cart {} cleared", cart_id)),
        Err(e) => Err(actix_web::error::ErrorInternalServerError(e.to_string())),
    }
}
