use std::fmt;

#[derive(Debug)]
pub enum AppError {
    DatabaseError(String),
    DateParsingError(String),
    InvalidCategory(String),
    InvalidDateMap(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DatabaseError(msg) => write!(f, "Terjadi kesalahan pada database {msg}"),
            Self::DateParsingError(msg) => {
                write!(
                    f,
                    "{msg} : Penulisan format yang benar YYYY-MM-DD (Contoh : 2026-12-16)"
                )
            }
            Self::InvalidCategory(msg) => write!(f, "Kategori {msg} tidak valid"),
            Self::InvalidDateMap(msg) => writeln!(
                f,
                "{msg} tidak valid. Format Penulisan YYYY-MM (Contoh: 2026-12)"
            ),
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        Self::DatabaseError(value.to_string())
    }
}

impl From<chrono::ParseError> for AppError {
    fn from(value: chrono::ParseError) -> Self {
        Self::DateParsingError(value.to_string())
    }
}
