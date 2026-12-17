use chrono::prelude::*;
use rusqlite::Connection;

use crate::errors::AppError;

#[derive(Debug)]
pub struct Expense {
    pub amount_cents: i64,
    pub category: ExpenseCategory,
    /// Tanggal terjadinya pengeluaran, format YYYY-MM-DD (Contoh : 2026-12-16)
    pub date: NaiveDate,
    pub note: Option<String>,
}

#[derive(Debug)]
pub struct ExpenseDb {
    pub id: i64,
    pub amount_cents: i64,
    pub category: ExpenseCategory,
    /// Tanggal terjadinya pengeluaran, format YYYY-MM-DD (Contoh : 2026-12-16)
    pub date: NaiveDate,
    pub note: Option<String>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExpenseCategory {
    Makan,
    Transport,
    Belanja,
    Tagihan,
    LainLain,
}

impl ExpenseCategory {
    pub fn to_str(&self) -> &'static str {
        match self {
            ExpenseCategory::Belanja => "Belanja",
            ExpenseCategory::LainLain => "Lainnya",
            ExpenseCategory::Makan => "Makan",
            ExpenseCategory::Tagihan => "Tagihan",
            ExpenseCategory::Transport => "Transport",
        }
    }
    pub fn from_str(str: &str) -> Result<Self, AppError> {
        match str.to_lowercase().as_str() {
            "belanja" => Ok(Self::Belanja),
            "lainnya" => Ok(Self::LainLain),
            "makan" => Ok(Self::Makan),
            "tagihan" => Ok(Self::Tagihan),
            "transport" => Ok(Self::Transport),
            _ => Err(AppError::InvalidCategory(String::from(str))),
        }
    }
}

pub fn parse_date(raw_date: &str) -> Result<NaiveDate, AppError> {
    let result = NaiveDate::parse_from_str(raw_date, "%Y-%m-%d")?;

    Ok(result)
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

pub fn list_expenses(
    conn: &Connection,
    category: Option<ExpenseCategory>,
    month: Option<String>,
) -> Result<Vec<ExpenseDb>, AppError> {
    let sql = include_str!("../sql/list_expense.sql");
    let mut data: Vec<ExpenseDb> = vec![];
    let category_sql = category.map(|n| n.to_str());

    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map((category_sql, month), |row| {
        let id: i64 = row.get("id")?;
        let amount_cents: i64 = row.get("amount_cents")?;
        let category: String = row.get("category")?;
        let date: NaiveDate = row.get("date")?;
        let note: Option<String> = row.get("note")?;

        Ok((id, amount_cents, category, date, note))
    })?;

    for row in rows {
        let (id, amount_cents, category, date, note) = row?;

        let new_data = ExpenseDb {
            id,
            amount_cents,
            category: ExpenseCategory::from_str(&category)?,
            date,
            note,
        };

        data.push(new_data);
    }

    Ok(data)
}
