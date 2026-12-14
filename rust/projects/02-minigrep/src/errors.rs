use std::fmt::{self};

#[derive(Debug)]
pub enum AppError {
    ReadFileError {
        error_message: String,
        file_name: String,
    },
    RegexError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFileError {
                error_message,
                file_name,
            } => {
                write!(
                    f,
                    "Terjadi kesalahan saat baca file '{file_name}' : {error_message}"
                )
            }
            Self::RegexError(msg) => write!(f, "Error regex : {msg}"),
        }
    }
}

impl From<regex::Error> for AppError {
    fn from(value: regex::Error) -> Self {
        AppError::RegexError(value.to_string())
    }
}
