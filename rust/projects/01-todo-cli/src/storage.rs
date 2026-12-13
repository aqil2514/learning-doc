use std::io::ErrorKind;

use crate::{error::TaskError, tasks};

pub fn save(task_list: &[tasks::Task]) -> Result<(), TaskError> {
    let json_data = serde_json::to_string_pretty(task_list)
        .map_err(|e| TaskError::ErrorJsonParsing(e.to_string()))?;

    std::fs::write("tasks.json", json_data).map_err(|e| TaskError::ErrorSaving(e.to_string()))?;

    Ok(())
}

pub fn load() -> Result<Vec<tasks::Task>, TaskError> {
    let data = match std::fs::read_to_string("tasks.json") {
        Ok(x) => x,
        Err(e) if e.kind() == ErrorKind::NotFound => String::from("[]"),
        Err(e) => return Err(TaskError::ErrorReading(e.to_string())),
    };

    let json =
        serde_json::from_str(&data).map_err(|e| TaskError::ErrorProcessing(e.to_string()))?;

    Ok(json)
}
