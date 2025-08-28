use serde::{Serialize, Deserialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cart {
    pub id: String,         // "cart:<uuid>"
    pub user_id: String,
    pub tickets: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticket {
    pub id: String,         // "ticket:<id>"
    pub reserved: bool,
    pub sold: bool,
}

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct Ticket {
//     pub id: String,
//     pub event_name: String,
//     pub price: u64,
//     pub quantity: u32,
//     pub seat_number: String,
//     pub status: String, // reserved, available, sold
// }

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct Cart {
//     pub id: String,
//     pub user_id: String,
//     pub tickets: Vec<String>, // daftar ticket_id
//     pub status: String,       // open, checkedout
// }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTicketRequest {
    pub ticket_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckoutRequest {
    pub user_id: String,
    pub tickets: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpireTicketRequest {
    pub ticket_id: String,
}
