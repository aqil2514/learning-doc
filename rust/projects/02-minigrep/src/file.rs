use crate::errors::AppError;

pub fn read_file(path: &str) -> Result<String, AppError> {
    std::fs::read_to_string(path).map_err(|e| AppError::ReadFileError {
        error_message: e.to_string(),
        file_name: String::from(path),
    })
}
