use surrealdb::engine::remote::ws::Client;
use surrealdb::{Error, Surreal};

use crate::models::ticket_status::TicketStatus;
use crate::models::ticket_struct::Ticket;

pub async fn create_ticket(db: &Surreal<Client>, ticket_id: &str) -> Result<Ticket, Error> {
    let ticket = Ticket {
        id: ticket_id.to_string(),
        status: TicketStatus::Available,
    };
    let _: Option<Ticket> = db
        .create(("ticket", ticket_id))
        .content(ticket.clone())
        .await?;
    Ok(ticket)
}

pub async fn update_ticket_status(
    db: &Surreal<Client>,
    ticket_id: &str,
    status: TicketStatus,
) -> Result<(), Error> {
    let _: Option<Ticket> = db
        .update(("ticket", ticket_id))
        .merge(serde_json::json!({ "status": status }))
        .await?;
    Ok(())
}

pub async fn get_ticket(db: &Surreal<Client>, ticket_id: &str) -> Result<Option<Ticket>, Error> {
    let ticket: Option<Ticket> = db.select(("ticket", ticket_id)).await?;
    Ok(ticket)
}
