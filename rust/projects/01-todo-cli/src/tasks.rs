use std::io;

use serde::{Deserialize, Serialize};

use crate::error::TaskError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub is_complete: bool,
}

#[derive(Debug)]
pub enum OperationMode {
    Read,
    Write(String),
}

#[derive(Debug)]
pub struct TaskOperationResult {
    pub mode: OperationMode,
}

pub fn add_task(
    task_list: &mut Vec<Task>,
    task_title: String,
) -> Result<TaskOperationResult, TaskError> {
    let biggest_id = task_list.iter().map(|b| b.id).max();
    let id = biggest_id.unwrap_or_default() + 1;

    let new_task = Task {
        id,
        is_complete: false,
        title: task_title,
    };

    task_list.push(new_task);

    Ok(TaskOperationResult {
        mode: OperationMode::Write(String::from("Tugas berhasil disimpan")),
    })
}

pub fn list_task(task_list: &[Task]) -> Result<TaskOperationResult, TaskError> {
    if task_list.is_empty() {
        println!("Tugas belum dibuat");

        return Ok(TaskOperationResult {
            mode: OperationMode::Read,
        });
    };

    for (i, task) in task_list.iter().enumerate() {
        let status = if task.is_complete {
            "Selesai"
        } else {
            "Belum Selesai"
        };
        println!("{}. {} ({}) - {}", i + 1, task.title, task.id, status);
    }

    Ok(TaskOperationResult {
        mode: OperationMode::Read,
    })
}

pub fn done_task(
    task_list: &mut [Task],
    id: Option<u32>,
) -> Result<TaskOperationResult, TaskError> {
    let task_id = get_task_id(id, "Berikan ID tugas yang ingin diselesaikan")?;

    match task_list.iter_mut().find(|n| n.id == task_id) {
        Some(x) => x.is_complete = true,
        None => return Err(TaskError::TaskIdNotFound),
    };

    Ok(TaskOperationResult {
        mode: OperationMode::Write(String::from("Tugas berhasil diperbarui")),
    })
}

pub fn remove_task(
    task_list: &mut Vec<Task>,
    id: Option<u32>,
) -> Result<TaskOperationResult, TaskError> {
    let task_id = get_task_id(id, "Berikan ID tugas yang ingin dihapus")?;

    let deleted_position = match task_list.iter().position(|n| n.id == task_id) {
        Some(x) => x,
        None => return Err(TaskError::TaskIdNotFound),
    };

    task_list.remove(deleted_position);

    Ok(TaskOperationResult {
        mode: OperationMode::Write(String::from("Tugas berhasil dihapus")),
    })
}

fn get_task_id(param_id: Option<u32>, input_message: &str) -> Result<u32, TaskError> {
    match param_id {
        Some(x) => Ok(x),
        None => {
            println!("{input_message}");
            let mut answer = String::new();
            io::stdin()
                .read_line(&mut answer)
                .map_err(|e| TaskError::InvalidMessage(e.to_string()))?;

            match answer.trim().parse::<u32>() {
                Ok(y) => Ok(y),
                Err(_) => Err(TaskError::TaskIdInvalid),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_task() {
        let mut tasks_list: Vec<Task> = vec![];
        add_task(&mut tasks_list, String::from("Test")).unwrap();
        assert_eq!(tasks_list[0].id, 1)
    }

    #[test]
    fn no_dupplicate_id() {
        let mut task_list: Vec<Task> = vec![];
        add_task(&mut task_list, String::from("Test 1")).unwrap();
        add_task(&mut task_list, String::from("Test 2")).unwrap();
        add_task(&mut task_list, String::from("Test 3")).unwrap();
        remove_task(&mut task_list, Some(2)).unwrap();
        add_task(&mut task_list, String::from("Test 4")).unwrap();

        let collection: Vec<u32> = task_list.iter().map(|n| n.id).collect();
        assert_eq!(collection, [1, 3, 4])
    }
}
