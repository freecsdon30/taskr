mod enums;
mod models;
mod tasks;
use clap::Parser;
use dotenvy::dotenv;
use std::env;
use std::fs;
use std::fs::OpenOptions;
use std::path::Path;

#[derive(Parser)]
#[command(name = "taskr", version = "1.0", about = "A simple task manager CLI")]
struct Cli {
    #[command(subcommand)]
    command: enums::Commands,
}

fn main() {
    dotenv().ok();

    let task_file_path = env::var("TASK_FILE_PATH").expect("Not able to locate file path for data");
    let data_file_path = Path::new(&task_file_path);

    if let Some(parent) = data_file_path.parent() {
        fs::create_dir_all(parent).expect("Failed to create folder");
    }
    
    let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true) 
            .open(data_file_path)
            .expect("Failed to open file");

    let args = Cli::parse();
    let user_command = args.command;

    match user_command {
        enums::Commands::Add { task } => tasks::add_task(task,&file),
        enums::Commands::ListAll => tasks::listall_task(),
        enums::Commands::Update { id, task } => {
            tasks::update_task(id, task);
        }
        enums::Commands::Remove { id } => tasks::remove_task(id),
    }
}
