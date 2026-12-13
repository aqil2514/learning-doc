use clap::{Parser, Subcommand};

#[derive(Debug, Subcommand)]
pub enum CommandList {
    /// Menambahkan tugas baru
    Add { title: String },
    /// Melihat tugas yang sudah ada
    List,
    /// Mengubah tugas jadi selesai
    Done { id: Option<u32> },
    /// Menghapus tugas
    Remove { id: Option<u32> },
}

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub action: CommandList,
}
