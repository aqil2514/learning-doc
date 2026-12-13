use clap::Parser;

use crate::{error::TaskError, tasks::OperationMode};
mod command;
mod error;
mod storage;
mod tasks;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), TaskError> {
    let cli = command::Cli::parse();
    let mut tasks: Vec<tasks::Task> = storage::load()?;

    let action = match cli.action {
        command::CommandList::Add { title } => tasks::add_task(&mut tasks, title),
        command::CommandList::List => tasks::list_task(&tasks),
        command::CommandList::Done { id } => tasks::done_task(&mut tasks, id),
        command::CommandList::Remove { id } => tasks::remove_task(&mut tasks, id),
    }?;

    if let OperationMode::Write(msg) = action.mode {
        storage::save(&tasks)?;

        println!("{msg}");
    }

    Ok(())
}
