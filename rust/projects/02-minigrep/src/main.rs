use clap::Parser;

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
    let command = command::Cli::parse();

    let full_text = file::read_file(&command.path)?;
    let result = search::search_text(&full_text, &command.pattern, command.ignore_case)?;

    for (i, text) in result {
        println!("{i}. {text}")
    }

    Ok(())
}
