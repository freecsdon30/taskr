use chrono::DateTime;
use chrono::Local;
use chrono::TimeZone;

use crate::models::Task;
use std::env;
use std::fs;
use std::{fs::File, io::BufReader};

//add task
pub fn add_task(task: String, file: &File) {
    let task_file_path = env::var("TASK_FILE_PATH").expect("Not able to locate file path for data");
    let task_file = File::open(&task_file_path).unwrap();

    let reader = BufReader::new(task_file);
    let mut tasks: Vec<Task> = match serde_json::from_reader(reader) {
        Ok(t) => t,
        Err(_) => {
            vec![]
        }
    };

    fs::write(task_file_path, "").unwrap();

    let current_id = (tasks.len() as u64) + 1;
    let current_task = Task {
        id: current_id,
        task: task,
        created_at: Local::now().timestamp(),
    };

    tasks.push(current_task);
    serde_json::to_writer_pretty(file, &tasks).expect("Failed to write JSON");
}

//remove task
pub fn remove_task(task_id: u64, file: &File) {
    let task_file_path = env::var("TASK_FILE_PATH").expect("Not able to locate file path for data");
    let task_file = File::open(&task_file_path).unwrap();

    let reader = BufReader::new(&task_file);
    let mut tasks: Vec<Task> = match serde_json::from_reader(reader) {
        Ok(t) => t,
        Err(_) => {
            vec![]
        }
    };
    tasks.retain(|task| task.id != task_id);
    println!("VECTOR: {:?}", tasks);

    fs::write(task_file_path, "").unwrap();
    serde_json::to_writer_pretty(file, &mut tasks).expect("Failed to write JSON");
}
//listall task
pub fn listall_task() {
    let task_file_path = env::var("TASK_FILE_PATH").expect("Not able to locate file path for data");
    let task_file = File::open(&task_file_path).unwrap();

    let reader = BufReader::new(task_file);
    let tasks: Vec<Task> = match serde_json::from_reader(reader) {
        Ok(t) => t,
        Err(_) => {
            vec![]
        }
    };
    println!("{:<5} | {:<20} | {:<25}", "ID", "Task", "Created At");
    println!("{}", "-".repeat(60));

    for task in tasks {
        let dt: DateTime<Local> = Local
            .timestamp_opt(task.created_at as i64, 0)
            .single()
            .expect("Invalid timestamp");
        println!(
            "{:<5} | {:<20} | {:<25}",
            task.id,
            task.task,
            dt.format("%d-%m-%Y %H:%M:%S")
        );
    }
}
//update task
pub fn update_task(task_id: u64, task: String) {
    println!("updating task with id: {} and new desc: {}", task_id, task);
}
