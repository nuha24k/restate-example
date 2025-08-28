use std::collections::HashSet;
use surrealdb::engine::remote::ws::Client;
use surrealdb::{Error, Surreal};
use crate::models::cart_struct::Cart;

pub async fn create_cart(
    db: &Surreal<Client>,
    cart_id: &str,
    user_id: &str,
) -> Result<Cart, Error> {
    let cart = Cart {
        id: cart_id.to_string(),
        user_id: user_id.to_string(),
        tickets: HashSet::new(),
    };
    let _: Option<Cart> = db.create(("cart", cart_id)).content(cart.clone()).await?;
    Ok(cart)
}

pub async fn add_ticket_to_cart(
    db: &Surreal<Client>,
    cart_id: &str,
    ticket_id: &str,
) -> Result<(), Error> {
    let mut cart: Option<Cart> = db.select(("cart", cart_id)).await?;
    if let Some(ref mut c) = cart {
        c.tickets.insert(ticket_id.to_string());
        let _: Option<Cart> = db
            .update(("cart", cart_id))
            .merge(serde_json::json!({ "tickets": c.tickets }))
            .await?;
    }
    Ok(())
}

pub async fn clear_cart(db: &Surreal<Client>, cart_id: &str) -> Result<(), Error> {
    let _: Option<Cart> = db
        .update(("cart", cart_id))
        .merge(serde_json::json!({ "tickets": HashSet::<String>::new() }))
        .await?;
    Ok(())
}
