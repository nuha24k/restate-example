use crate::dtos::checkout_request::CheckoutRequest;
use crate::auxiliary::{email_client::EmailClient, payment_client::PaymentClient};
use restate_sdk::prelude::*;

#[restate_sdk::service]
pub(crate) trait CheckoutService {
    async fn handle(request: Json<CheckoutRequest>) -> Result<bool, HandlerError>;
}

pub struct CheckoutServiceImpl;

impl CheckoutService for CheckoutServiceImpl {
    async fn handle(
        &self,
        mut ctx: Context<'_>,
        Json(CheckoutRequest { user_id, tickets }): Json<CheckoutRequest>,
    ) -> Result<bool, HandlerError> {
        let total_price = tickets.len() as f64 * 40.0;

        let idempotency_key = ctx.rand_uuid().to_string();

        let pay_client = PaymentClient::new();
        let success = ctx
            .run(|| pay_client.call(&idempotency_key, total_price))
            .await?;

        if success {
            ctx.run(|| EmailClient::notify_user_of_payment_success(&user_id))
                .await?;
        } else {
            ctx.run(|| EmailClient::notify_user_of_payment_failure(&user_id))
                .await?;
        }
        Ok(success)
    }
}
