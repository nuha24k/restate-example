use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cart {
    pub id: String,
    pub user_id: String,
    pub tickets: HashSet<String>,
}