use actix_web::{post, web, Error};
use surrealdb::engine::remote::ws::Client;
use surrealdb::Surreal;

#[post("/create_ticket/{ticket_id}")]
pub async fn create_ticket_handler(
    path: web::Path<String>,
    db: web::Data<Surreal<Client>>,
) -> Result<web::Json<crate::models::ticket_struct::Ticket>, Error> {
    let ticket_id = path.into_inner();
    match crate::repositories::ticket_repo::create_ticket(db.get_ref(), &ticket_id).await {
        Ok(ticket) => Ok(web::Json(ticket)),
        Err(e) => Err(actix_web::error::ErrorInternalServerError(e.to_string())),
    }
}
