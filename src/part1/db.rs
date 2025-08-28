// src/db.rs
use surrealdb::engine::remote::ws::{Ws, Client};
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

pub type DB = Surreal<Client>;

/// Membuat koneksi ke SurrealDB
pub async fn connect_db() -> DB {
    let db = Surreal::new::<Ws>("localhost:8000")
        .await
        .expect("Gagal konek ke SurrealDB");

    db.signin(Root {
        username: "root",
        password: "root",
    })
    .await
    .expect("Signin gagal");

    db.use_ns("test").use_db("test")
        .await
        .expect("Gagal pilih namespace/database");

    db
}
