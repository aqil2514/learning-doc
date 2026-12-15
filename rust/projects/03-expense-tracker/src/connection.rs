use rusqlite::Connection;

use crate::errors::AppError;

pub fn get_connection() -> Result<Connection, AppError> {
    let conn = Connection::open("expense.db")?;

    Ok(conn)
}

pub fn create_table_expense(conn: &Connection) -> Result<(), AppError> {
    let sql = include_str!("../sql/expense_table.sql");
    conn.execute(sql, ())?;

    Ok(())
}
