use std::collections::HashSet;
use restate_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use crate::db::connect_db;
use crate::models::{Cart, Ticket};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CheckoutRequest {
    pub(crate) user_id: String,
    pub(crate) tickets: HashSet<String>,
}

#[restate_sdk::service]
pub(crate) trait CheckoutService {
    async fn handle(request: Json<CheckoutRequest>) -> Result<bool, HandlerError>;
}

pub struct CheckoutServiceImpl;

impl CheckoutService for CheckoutServiceImpl {
    async fn handle(
        &self,
        _ctx: Context<'_>,
        Json(CheckoutRequest { user_id, tickets }): Json<CheckoutRequest>,
    ) -> Result<bool, HandlerError> {
        let db = connect_db().await;

        // Pastikan semua tiket masih reserved (belum expired/sold)
        for t_id in &tickets {
            let ticket: Option<Ticket> = db.select(("ticket", t_id)).await?;
            match ticket {
                Some(t) if t.reserved && !t.sold => continue,
                _ => return Ok(false), // ada tiket yang invalid
            }
        }

        // Tandai semua tiket sebagai sold
        for t_id in &tickets {
            if let Some(mut t) = db.select::<Option<Ticket>>(("ticket", t_id)).await? {
                t.sold = true;
                t.reserved = false;
                db.update::<Option<Ticket>>(("ticket", t_id)).content(t).await?;
            }
        }

        // Hapus cart user setelah checkout berhasil
        let _ = db.delete::<Option<Cart>>(("cart", &user_id)).await;
        Ok(true)
    }
}
