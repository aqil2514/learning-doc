use std::fmt::{self};

#[derive(Debug)]
pub enum AppError {
    WordNotFound,
    PathNotFound,
    ReadFileError {
        error_message: String,
        file_name: String,
    },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::PathNotFound => write!(f, "Path tempat mencarinya belum diberikan"),
            AppError::WordNotFound => write!(f, "Kata yang ingin dicari belum diberikan"),
            AppError::ReadFileError {
                error_message,
                file_name,
            } => {
                write!(
                    f,
                    "Terjadi kesalahan saat baca file '{file_name}' : {error_message}"
                )
            }
        }
    }
}
