use clap::Subcommand;

#[derive(Subcommand, Clone)]
pub enum Commands {
    Add { task: String },
    Remove { id: u64 },
    Update { id: u64, task: String },
    ListAll,
}
