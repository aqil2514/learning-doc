use crate::{errors::AppError, expense::parse_date};

mod connection;
mod errors;
mod expense;

fn main() -> Result<(), AppError> {
    let conn = connection::get_connection()?;
    let test1 = expense::Expense {
        amount_cents: 250000,
        category: expense::ExpenseCategory::Belanja,
        date: parse_date("2026-12-15")?,
        note: None,
    };

    let test2 = expense::Expense {
        amount_cents: 14000,
        category: expense::ExpenseCategory::Makan,
        date: parse_date("2026-1-1")?,
        note: Some(String::from("Nasi padang")),
    };

    connection::create_table_expense(&conn)?;

    expense::add_expense(&conn, &test1)?;
    expense::add_expense(&conn, &test2)?;
    let list = expense::list_expenses(&conn, None)?;
    let makan_list = expense::list_expenses(&conn, Some(expense::ExpenseCategory::Makan))?;

    println!("{list:?}");
    println!("{makan_list:?}");

    Ok(())
}
