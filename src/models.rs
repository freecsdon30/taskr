use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Task {
    pub id: u64,
    pub task: String,
    pub created_at: i64,
}
