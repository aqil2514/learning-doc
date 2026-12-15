use rusqlite::Connection;

use crate::errors::AppError;

#[derive(Debug)]
pub struct Expense {
    pub amount_cents: i64,
    pub category: ExpenseCategory,
    pub date: String,
    pub note: Option<String>,
}

#[derive(Debug)]
pub enum ExpenseCategory {
    Makan,
    Transport,
    Belanja,
    Tagihan,
    LainLain,
}

impl ExpenseCategory {
    pub fn to_str(&self) -> &str {
        match self {
            ExpenseCategory::Belanja => "Belanja",
            ExpenseCategory::LainLain => "Lainnya",
            ExpenseCategory::Makan => "Makan",
            ExpenseCategory::Tagihan => "Tagihan",
            ExpenseCategory::Transport => "Transport",
        }
    }
}

pub fn add_expense(conn: &Connection, expense: &Expense) -> Result<(), AppError> {
    let sql = include_str!("../sql/add_expense.sql");

    conn.execute(
        sql,
        (
            expense.amount_cents,
            expense.category.to_str(),
            &expense.date,
            &expense.note,
        ),
    )?;

    Ok(())
}
