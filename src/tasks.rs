use crate::models;
use crate::models::Task;
use crate::models::TaskStatus;
use chrono::DateTime;
use chrono::Local;
use chrono::TimeZone;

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
        status: TaskStatus::TODO,
    };

    tasks.push(current_task);
    serde_json::to_writer_pretty(file, &tasks).expect("Failed to write JSON");
    listall_task();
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

    fs::write(task_file_path, "").unwrap();
    serde_json::to_writer_pretty(file, &mut tasks).expect("Failed to write JSON");
    listall_task();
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
    println!(
        "{:<5} | {:<50} | {:<25} | {:<9}",
        "ID", "Task", "Created At", "Status"
    );
    println!("{}", "-".repeat(99));

    for task in tasks {
        let dt: DateTime<Local> = Local
            .timestamp_opt(task.created_at as i64, 0)
            .single()
            .expect("Invalid timestamp");
        println!(
            "{:<5} | {:<50.50} | {:<25} | {:<9}",
            task.id,
            task.task,
            dt.format("%d-%m-%Y %H:%M:%S"),
            format!("{:?}", task.status),
        );
    }
}
//update status of task
pub fn update_status(task_id: u64, new_status: models::TaskStatus, file: &File) {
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
    if let Some(task) = tasks.iter_mut().find(|t| t.id == task_id) {
        task.status = new_status;
    }
    serde_json::to_writer_pretty(file, &mut tasks).expect("Failed to write JSON");
    listall_task();
}
