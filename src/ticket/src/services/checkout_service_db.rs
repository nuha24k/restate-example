use surrealdb::engine::remote::ws::Client;
use surrealdb::Surreal;

use crate::models::cart_struct::Cart;
use crate::models::ticket_status::TicketStatus;
use crate::dtos::checkout_request::CheckoutRequest;
use crate::repositories::ticket_repo::{update_ticket_status, get_ticket};
use crate::repositories::cart_repo::{create_cart, add_ticket_to_cart, clear_cart};

pub struct CheckoutServiceDb;

impl CheckoutServiceDb {
    /// Proses checkout:
    /// - Membuat cart baru untuk user
    /// - Menandai semua tiket dalam request sebagai `Reserved`
    /// - Menambahkan tiket ke cart
    pub async fn handle_checkout(
        db: &Surreal<Client>,
        request: CheckoutRequest,
    ) -> Result<Cart, Box<dyn std::error::Error + Send + Sync>> {
        let cart_id = format!("cart:{}", uuid::Uuid::new_v4());

        // Buat cart kosong
        let mut cart = create_cart(db, &cart_id, &request.user_id).await?;

        // Update tiket menjadi Reserved dan tambahkan ke cart
        for ticket_id in &request.tickets {
            // Pastikan tiket ada di DB
            if let Some(_) = get_ticket(db, ticket_id).await? {
                update_ticket_status(db, ticket_id, TicketStatus::Reserved).await?;
                add_ticket_to_cart(db, &cart.id, ticket_id).await?;
                cart.tickets.insert(ticket_id.clone());
            }
        }

        Ok(cart)
    }

    /// Membatalkan (unreserve) semua tiket dalam cart
    pub async fn cancel_checkout(
        db: &Surreal<Client>,
        cart: &Cart,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        for ticket_id in &cart.tickets {
            update_ticket_status(db, ticket_id, TicketStatus::Available).await?;
        }

        // Clear isi cart di DB
        clear_cart(db, &cart.id).await?;
        Ok(())
    }
}
