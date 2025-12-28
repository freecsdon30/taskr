use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct Task {
    pub id: u64,
    pub task: String,
    pub created_at: i64,
    pub status: TaskStatus,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, ValueEnum)]
pub enum TaskStatus {
    TODO,
    DONE,
    CANCELLED,
}
