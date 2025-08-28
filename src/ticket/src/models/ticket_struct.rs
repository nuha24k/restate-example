use serde::{Deserialize, Serialize};
use crate::models::ticket_status::TicketStatus;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Ticket {
    pub id: String,
    pub status: TicketStatus,
}