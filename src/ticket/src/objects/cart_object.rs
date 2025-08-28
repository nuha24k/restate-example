use std::collections::HashSet;
use std::time::Duration;

use crate::dtos::checkout_request::CheckoutRequest;
use crate::objects::ticket_object::TicketObjectClient;
use crate::services::checkout_service::CheckoutServiceClient;
use restate_sdk::prelude::*;

#[restate_sdk::object]
pub(crate) trait CartObject {
    #[name = "addTicket"]
    async fn add_ticket(ticket_id: String) -> Result<bool, HandlerError>;
    async fn checkout() -> Result<bool, HandlerError>;
    #[name = "expireTicket"]
    async fn expire_ticket(ticket_id: String) -> Result<(), HandlerError>;
}

pub struct CartObjectImpl;

impl CartObject for CartObjectImpl {
    async fn add_ticket(
        &self,
        ctx: ObjectContext<'_>,
        ticket_id: String,
    ) -> Result<bool, HandlerError> {
        let reservation_success = ctx
            .object_client::<TicketObjectClient>(ticket_id.clone())
            .reserve()
            .call()
            .await?;

        if reservation_success {
            let mut tickets = ctx
                .get::<Json<HashSet<String>>>("tickets")
                .await?
                .unwrap_or_default()
                .into_inner();
            tickets.insert(ticket_id.clone());
            ctx.set("tickets", Json(tickets));

            ctx.object_client::<CartObjectClient>(ctx.key())
                .expire_ticket(ticket_id.clone())
                .send_after(Duration::from_secs(15 * 60));
        }

        Ok(reservation_success)
    }

    async fn checkout(&self, ctx: ObjectContext<'_>) -> Result<bool, HandlerError> {
        let tickets = ctx
            .get::<Json<HashSet<String>>>("tickets")
            .await?
            .unwrap_or_default()
            .into_inner();

        if tickets.is_empty() {
            return Ok(false);
        }

        let success = ctx
            .service_client::<CheckoutServiceClient>()
            .handle(Json(CheckoutRequest {
                user_id: ctx.key().parse()?,
                tickets: tickets.clone(),
            }))
            .call()
            .await?;

        if success {
            for ticket_id in tickets {
                ctx.object_client::<TicketObjectClient>(ticket_id)
                    .mark_as_sold()
                    .send();
            }
            ctx.clear("tickets");
        }

        Ok(success)
    }

    async fn expire_ticket(
        &self,
        ctx: ObjectContext<'_>,
        ticket_id: String,
    ) -> Result<(), HandlerError> {
        let mut tickets = ctx
            .get::<Json<HashSet<String>>>("tickets")
            .await?
            .unwrap_or_default()
            .into_inner();

        if tickets.remove(&ticket_id) {
            ctx.set("tickets", Json(tickets));

            ctx.object_client::<TicketObjectClient>(ticket_id)
                .unreserve()
                .send();
        }

        Ok(())
    }
}
