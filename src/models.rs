use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Task {
    pub id: u64,
    pub task: String,
    pub created_at: u64,
}
