use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;
use surrealdb::Error;
use serde::{Serialize, Deserialize};
use std::collections::HashSet;

// use crate::models::ticket_status::TicketStatus;

// /// Struct untuk tiket
// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct Ticket {
//     pub id: String,
//     pub status: TicketStatus,
// }

// /// Struct untuk cart
// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct Cart {
//     pub id: String,
//     pub user_id: String,
//     pub tickets: HashSet<String>,
// }

/// Connect ke SurrealDB
pub async fn connect_db() -> Result<Surreal<Client>, Error> {
    let db = Surreal::new::<Ws>("localhost:8000").await?;
    db.signin(Root {
        username: "root",
        password: "root",
    }).await?;
    db.use_ns("test").use_db("test").await?;
    Ok(db)
}

// ---------------- REPO UNTUK TICKET ----------------

// pub async fn create_ticket(db: &Surreal<Client>, ticket_id: &str) -> Result<Ticket, Error> {
//     let ticket = Ticket {
//         id: ticket_id.to_string(),
//         status: TicketStatus::Available,
//     };
//     let _: Option<Ticket> = db.create(("ticket", ticket_id)).content(&ticket).await?;
//     Ok(ticket)
// }

// pub async fn update_ticket_status(db: &Surreal<Client>, ticket_id: &str, status: TicketStatus) -> Result<(), Error> {
//     db.update(("ticket", ticket_id))
//         .merge(serde_json::json!({ "status": status }))
//         .await?;
//     Ok(())
// }

// pub async fn get_ticket(db: &Surreal<Client>, ticket_id: &str) -> Result<Option<Ticket>, Error> {
//     let ticket: Option<Ticket> = db.select(("ticket", ticket_id)).await?;
//     Ok(ticket)
// }

// ---------------- REPO UNTUK CART ----------------

// pub async fn create_cart(db: &Surreal<Client>, cart_id: &str, user_id: &str) -> Result<Cart, Error> {
//     let cart = Cart {
//         id: cart_id.to_string(),
//         user_id: user_id.to_string(),
//         tickets: HashSet::new(),
//     };
//     let _: Option<Cart> = db.create(("cart", cart_id)).content(&cart).await?;
//     Ok(cart)
// }

// pub async fn add_ticket_to_cart(db: &Surreal<Client>, cart_id: &str, ticket_id: &str) -> Result<(), Error> {
//     let mut cart: Option<Cart> = db.select(("cart", cart_id)).await?;
//     if let Some(ref mut c) = cart {
//         c.tickets.insert(ticket_id.to_string());
//         db.update(("cart", cart_id))
//             .merge(serde_json::json!({ "tickets": c.tickets }))
//             .await?;
//     }
//     Ok(())
// }

// pub async fn clear_cart(db: &Surreal<Client>, cart_id: &str) -> Result<(), Error> {
//     db.update(("cart", cart_id))
//         .merge(serde_json::json!({ "tickets": HashSet::<String>::new() }))
//         .await?;
//     Ok(())
// }
