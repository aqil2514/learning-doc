use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
/// Cari pola regex di dalam file teks
pub struct Cli {
    /// Pola regex yang dicari
    pub pattern: String,

    /// Path file dari teks yang ingin dicari
    pub path: String,

    #[arg(short, long)]
    /// Abaikan kapital?
    pub ignore_case: bool,
}
