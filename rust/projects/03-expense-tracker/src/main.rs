use clap::Parser;

use crate::{connection::create_table_expense, errors::AppError};

mod cli;
mod cli_mapper;
mod connection;
mod errors;
mod expense;
mod reports;

fn main() -> Result<(), AppError> {
    let conn = connection::get_connection()?;

    create_table_expense(&conn)?;

    let cli = cli::Cli::parse();
    match cli.commands {
        cli::ExpenseTrackerCli::Add {
            nominal,
            category,
            note,
            date,
        } => {
            let mapped_data = cli_mapper::map_to_expense(nominal, category, note, date)?;

            expense::add_expense(&conn, &mapped_data)?;

            println!("Transaksi berhasil ditambah");
        }
        cli::ExpenseTrackerCli::List { category } => {
            let category = cli_mapper::map_category(category)?;

            let lists = expense::list_expenses(&conn, category, None)?;

            reports::print_list(&lists);
        }
        cli::ExpenseTrackerCli::Report { month } => {
            let month = cli_mapper::map_month(month)?;

            let lists = expense::list_expenses(&conn, None, month)?;

            reports::print_report(&lists);
        }
    }

    Ok(())
}
