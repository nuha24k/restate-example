use crate::checkout_service::{CheckoutRequest, CheckoutServiceClient};
use crate::db::connect_db;
use crate::models::Cart;
use crate::ticket_object::TicketObjectClient;
use restate_sdk::prelude::*;
use std::collections::HashSet;
use std::time::Duration;

#[restate_sdk::object]
pub(crate) trait CartObject {
    #[name = "addTicket"]
    async fn add_ticket(ticket_id: String) -> Result<bool, HandlerError>;
    async fn checkout(user_id: String) -> Result<bool, HandlerError>;
    #[name = "expireTicket"]
    async fn expire_ticket(ticket_id: String) -> Result<(), HandlerError>;
}

pub struct CartObjectImpl;

impl CartObject for CartObjectImpl {
    // Tambah tiket ke cart + simpan ke SurrealDB
    async fn add_ticket(
        &self,
        ctx: ObjectContext<'_>,
        ticket_id: String,
    ) -> Result<bool, HandlerError> {
        // Step 1: reserve tiket
        let reservation_success = ctx
            .object_client::<TicketObjectClient>(ticket_id.clone())
            .reserve()
            .call()
            .await?;

        if reservation_success {
            // Step 2: simpan ke DB
            let db = connect_db().await;
            let cart_id = ctx.key().to_string();

            let mut cart: Option<Cart> = db.select(("cart", &cart_id)).await?;

            if let Some(ref mut c) = cart {
                c.tickets.insert(ticket_id.clone());
                db.update::<Option<Cart>>(("cart", &cart_id))
                    .content(c.clone())
                    .await?;
            } else {
                let new_cart = Cart {
                    id: format!("cart:{}", cart_id),
                    user_id: cart_id.clone(),
                    tickets: HashSet::from([ticket_id.clone()]),
                };
                db.create::<Option<Cart>>(("cart", &cart_id))
                    .content(new_cart)
                    .await?;
            }

            // Step 3: set expire timer
            ctx.object_client::<CartObjectClient>(ctx.key())
                .expire_ticket(ticket_id.clone())
                .send_after(Duration::from_secs(15 * 60));
        }
        Ok(reservation_success)
    }

    // Checkout cart
    async fn checkout(
        &self,
        ctx: ObjectContext<'_>,
        user_id: String,
    ) -> Result<bool, HandlerError> {
        let db = connect_db().await;
        let cart_id = ctx.key().to_string();

        let cart: Option<Cart> = db.select(("cart", &cart_id)).await?;
        if let Some(c) = cart {
            // panggil checkout service
            let success = ctx
                .service_client::<CheckoutServiceClient>()
                .handle(Json(CheckoutRequest {
                    user_id,
                    tickets: c.tickets.clone(),
                }))
                .call()
                .await?;

            if success {
                // update tiket jadi sold
                for t in c.tickets {
                    ctx.object_client::<TicketObjectClient>(t.clone())
                        .mark_as_sold()
                        .send();
                }
                // hapus cart
                db.delete::<Option<Cart>>(("cart", &cart_id)).await?;
            }
            Ok(success)
        } else {
            Ok(false)
        }
    }

    // Expire tiket
    async fn expire_ticket(
        &self,
        ctx: ObjectContext<'_>,
        ticket_id: String,
    ) -> Result<(), HandlerError> {
        let db = connect_db().await;
        let cart_id = ctx.key().to_string();

        // update tiket jadi unreserved
        ctx.object_client::<TicketObjectClient>(ticket_id.clone())
            .unreserve()
            .send();

        // hapus tiket dari cart
        let result: Option<Cart> = db.select(("cart", &cart_id)).await?;
        if let Some(mut cart) = result {
            cart.tickets.remove(&ticket_id);
            db.update::<Option<Cart>>(("cart", &cart_id)).content(cart).await?;
        }
        Ok(())
    }
}
