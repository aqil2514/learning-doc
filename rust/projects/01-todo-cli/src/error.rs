use std::fmt;

#[derive(Debug)]
pub enum TaskError {
    TaskIdNotFound,
    TaskIdInvalid,
    ErrorReading(String),
    ErrorProcessing(String),
    ErrorJsonParsing(String),
    ErrorSaving(String),
    InvalidMessage(String),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TaskIdInvalid => write!(f, "Id tugas tidak valid"),
            Self::TaskIdNotFound => write!(f, "Id tugas tidak ditemukan"),
            Self::ErrorProcessing(msg) => {
                write!(f, "Terjadi kesalahan saat memproses data : {msg}")
            }
            Self::ErrorReading(msg) => write!(f, "Terjadi kesalahan saat membuka data : {msg}"),
            Self::ErrorJsonParsing(msg) => {
                write!(f, "Ada kesalahan saat parsing dari JSON : {msg}")
            }
            Self::ErrorSaving(msg) => write!(f, "Terjadi kesalahan saat save data : {msg}"),
            Self::InvalidMessage(msg) => write!(f, "Pesan yang dikirim tidak valid : {msg}"),
        }
    }
}
