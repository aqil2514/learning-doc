use crate::errors::AppError;

mod connection;
mod errors;
mod expense;
mod reports;

fn main() -> Result<(), AppError> {
    let conn = connection::get_connection()?;

    connection::create_table_expense(&conn)?;

    let list = expense::list_expenses(&conn, None)?;

    reports::print_report(&list);

    Ok(())
}
