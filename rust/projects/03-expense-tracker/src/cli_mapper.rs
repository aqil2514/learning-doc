use crate::{
    errors::AppError,
    expense::{Expense, ExpenseCategory, parse_date},
};
use chrono::prelude::*;

pub fn map_to_expense(
    nominal: i64,
    category: String,
    note: Option<String>,
    date: Option<String>,
) -> Result<Expense, AppError> {
    let date = match date {
        Some(d) => parse_date(&d)?,
        None => Local::now().date_naive(),
    };
    let category = ExpenseCategory::from_str(&category)?;

    Ok(Expense {
        amount_cents: nominal * 100,
        note,
        date,
        category,
    })
}

pub fn map_category(category: Option<String>) -> Result<Option<ExpenseCategory>, AppError> {
    match category {
        Some(n) => Ok(Some(ExpenseCategory::from_str(&n)?)),
        None => Ok(None),
    }
}

pub fn map_month(month: Option<String>) -> Result<Option<String>, AppError> {
    match month {
        Some(n) => {
            let with_date = format!("{n}-01");
            let mapped_date = parse_date(&with_date).map_err(|_| AppError::InvalidDateMap(n))?;

            Ok(Some(mapped_date.format("%Y-%m").to_string()))
        }
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_month_valid() {
        let result = map_month(Some("2026-12".to_string())).unwrap();

        assert_eq!(result, Some("2026-12".to_string()))
    }

    #[test]
    fn map_month_bulan_selalu_dua_digit() {
        let result = map_month(Some("2026-1".to_string())).unwrap().unwrap();

        assert_eq!(result, "2026-01".to_string())
    }

    #[test]
    fn map_month_none_hasilkan_none() {
        let result = map_month(None).unwrap();

        assert_eq!(result, None)
    }

    #[test]
    fn map_month_salah_error_invalid_date() {
        let result = map_month(Some("2026-13".to_string()));

        assert!(matches!(result, Err(AppError::InvalidDateMap(_msg))))
    }
}
