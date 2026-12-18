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

#[derive(Debug, PartialEq)]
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

#[cfg(test)]
mod tests {
    use crate::connection;

    use super::*;

    #[test]
    fn jumlah_1_dan_nominal_sama() {
        let conn = Connection::open_in_memory().unwrap();
        connection::create_table_expense(&conn).unwrap();

        let dummy = Expense {
            amount_cents: 25000,
            category: ExpenseCategory::Makan,
            date: NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
            note: Some("Nasi padang".to_string()),
        };

        add_expense(&conn, &dummy).unwrap();

        let list = list_expenses(&conn, None, None).unwrap();

        let expected_data = vec![ExpenseDb {
            id: 1,
            amount_cents: 25000,
            category: ExpenseCategory::Makan,
            date: NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
            note: Some("Nasi padang".to_string()),
        }];

        assert_eq!(list.len(), 1);
        assert_eq!(list, expected_data);
    }

    fn open_and_write_data() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        connection::create_table_expense(&conn).unwrap();

        let dummies = vec![
            Expense {
                amount_cents: 25000,
                category: ExpenseCategory::Makan,
                date: NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
                note: Some("Nasi padang".to_string()),
            },
            Expense {
                amount_cents: 100000,
                category: ExpenseCategory::Belanja,
                date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                note: Some("Kebutuhan bulanan".to_string()),
            },
            Expense {
                amount_cents: 5000,
                category: ExpenseCategory::Makan,
                date: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
                note: Some("Nasi kuning".to_string()),
            },
        ];

        for dummy in dummies {
            add_expense(&conn, &dummy).unwrap()
        }
        conn
    }

    #[test]
    fn tanpa_filter_semua_keluar_3() {
        let conn = open_and_write_data();

        let list = list_expenses(&conn, None, None).unwrap();

        assert_eq!(list.len(), 3)
    }

    #[test]
    fn filter_makan_keluar_2() {
        let conn = open_and_write_data();

        let list: Vec<ExpenseDb> =
            list_expenses(&conn, Some(ExpenseCategory::Makan), None).unwrap();

        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|n| n.category == ExpenseCategory::Makan))
    }

    #[test]
    fn filter_bulan_2026_12_keluar_2() {
        let conn = open_and_write_data();

        let list = list_expenses(&conn, None, Some("2026-12".to_string())).unwrap();

        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|n| {
            let year = n.date.year();
            let month = n.date.month();
            let result = format!("{year}-{month:02}");

            result == "2026-12"
        }))
    }

    #[test]
    fn filter_bulan_2026_12_dan_makan_keluar_1() {
        let conn = open_and_write_data();

        let list = list_expenses(
            &conn,
            Some(ExpenseCategory::Makan),
            Some("2026-12".to_string()),
        )
        .unwrap();

        assert_eq!(list.len(), 1)
    }
}
