use clap::Subcommand;
use crate::models::TaskStatus;

#[derive(Subcommand, Clone)]
pub enum Commands {
    Add { task: String },
    Remove { id: u64 },
    List,
    Status{id: u64, status: TaskStatus},
}
