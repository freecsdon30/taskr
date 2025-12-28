use crate::models::Task;
use std::fs::File;

//add task
pub fn add_task(task: String, file: &File) {
    let mut tasks: Vec<Task> = serde_json::from_reader(file).unwrap_or_else(|_| vec![]);
    let current_task = Task {
        id: 34,
        task: task,
        created_at: 2342423,
    };
    tasks.push(current_task);
    serde_json::to_writer_pretty(file, &tasks).expect("Failed to write JSON");
}
//remove task
pub fn remove_task(task_id: u64) {
    println!("successfully removed task with id: {}", task_id);
}
//listall task
pub fn listall_task() {
    println!("showing all tasks");
}
//update task
pub fn update_task(task_id: u64, task: String) {
    println!("updating task with id: {} and new desc: {}", task_id, task);
}
