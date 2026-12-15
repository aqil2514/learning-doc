use crate::errors::AppError;

mod connection;
mod errors;
mod expense;

fn main() -> Result<(), AppError> {
    let conn = connection::get_connection()?;
    let test1 = expense::Expense {
        amount_cents: 250000,
        category: expense::ExpenseCategory::Belanja,
        date: String::from("15122026"),
        note: None,
    };
    let test2 = expense::Expense {
        amount_cents: 14000,
        category: expense::ExpenseCategory::Makan,
        date: String::from("15122026"),
        note: Some(String::from("Nasi padang")),
    };

    connection::create_table_expense(&conn)?;

    expense::add_expense(&conn, &test1)?;
    expense::add_expense(&conn, &test2)?;

    Ok(())
}
