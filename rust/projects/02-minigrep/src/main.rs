use crate::{command::parse_args, file::read_file};

mod command;
mod errors;
mod file;
mod search;

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

fn run() -> Result<(), errors::AppError> {
    let args: Vec<String> = std::env::args().collect();

    let command = parse_args(&args)?;

    let full_text = read_file(&command.path)?;
    let result = search::search_text(&full_text, &command.word, command.ignore_case);

    for (i, text) in result {
        println!("{i}. {text}")
    }

    Ok(())
}
