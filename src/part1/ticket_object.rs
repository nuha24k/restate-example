use restate_sdk::prelude::*;
use crate::db::connect_db;
use crate::models::Ticket;

#[restate_sdk::object]
pub(crate) trait TicketObject {
    async fn reserve() -> Result<bool, HandlerError>;
    async fn unreserve() -> Result<(), HandlerError>;
    #[name = "markAsSold"]
    async fn mark_as_sold() -> Result<(), HandlerError>;
}

pub struct TicketObjectImpl;

impl TicketObject for TicketObjectImpl {
    async fn reserve(&self, ctx: ObjectContext<'_>) -> Result<bool, HandlerError> {
        let db = connect_db().await;
        let ticket_id = ctx.key().to_string();

        let mut ticket: Option<Ticket> = db.select(("ticket", &ticket_id)).await?;
        match ticket {
            Some(mut t) => {
                if t.reserved || t.sold {
                    Ok(false) // sudah reserved/sold
                } else {
                    t.reserved = true;
                    db.update::<Option<Ticket>>(("ticket", &ticket_id)).content(t).await?;
                    Ok(true)
                }
            }
            None => {
                // jika belum ada, buat baru dengan reserved = true
                let new_ticket = Ticket {
                    id: format!("ticket:{}", ticket_id),
                    reserved: true,
                    sold: false,
                };
                db.create::<Option<Ticket>>(("ticket", &ticket_id)).content(new_ticket).await?;
                Ok(true)
            }
        }
    }

    async fn unreserve(&self, ctx: ObjectContext<'_>) -> Result<(), HandlerError> {
        let db = connect_db().await;
        let ticket_id = ctx.key().to_string();

        if let Some(mut t) = db.select::<Option<Ticket>>(("ticket", &ticket_id)).await? {
            t.reserved = false;
            db.update::<Option<Ticket>>(("ticket", &ticket_id)).content(t).await?;
        }
        Ok(())
    }

    async fn mark_as_sold(&self, ctx: ObjectContext<'_>) -> Result<(), HandlerError> {
        let db = connect_db().await;
        let ticket_id = ctx.key().to_string();

        if let Some(mut t) = db.select::<Option<Ticket>>(("ticket", &ticket_id)).await? {
            t.sold = true;
            t.reserved = false;
            db.update::<Option<Ticket>>(("ticket", &ticket_id)).content(t).await?;
        }
        Ok(())
    }
}
