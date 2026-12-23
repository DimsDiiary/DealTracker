use std::fs;
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Error as SqliteError, ErrorCode};

use crate::infrastructure::config::database_config::DatabaseConfig;

pub type SharedConnection = Arc<Mutex<Connection>>;

const SCHEMA_SQL: &str = "
    PRAGMA foreign_keys = ON;

    CREATE TABLE IF NOT EXISTS clients (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        phone TEXT NOT NULL,
        email TEXT NOT NULL,
        company TEXT NOT NULL,
        status INTEGER NOT NULL,
        created_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS orders (
        id INTEGER PRIMARY KEY,
        client_id INTEGER NOT NULL,
        service TEXT NOT NULL,
        description TEXT NOT NULL,
        total_amount INTEGER NOT NULL,
        status INTEGER NOT NULL,
        created_at TEXT NOT NULL,
        due_date TEXT NOT NULL,
        FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE
    );

    CREATE TABLE IF NOT EXISTS payments (
        id INTEGER PRIMARY KEY,
        order_id INTEGER NOT NULL,
        amount INTEGER NOT NULL,
        payment_method TEXT NOT NULL,
        payment_at TEXT NOT NULL,
        reference TEXT NOT NULL,
        FOREIGN KEY (order_id) REFERENCES orders(id) ON DELETE CASCADE
    );

    CREATE TABLE IF NOT EXISTS activities (
        id INTEGER PRIMARY KEY,
        client_id INTEGER NOT NULL,
        activity_type TEXT NOT NULL,
        description TEXT NOT NULL,
        created_at TEXT NOT NULL,
        FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE
    );
";

/// Opens a local SQLite connection (or in-memory for tests) and runs idempotent migrations.
pub fn open_sqlite_connection(config: &DatabaseConfig) -> Result<SharedConnection, String> {
    let conn = if config.is_in_memory() {
        Connection::open_in_memory().map_err(|e| e.to_string())?
    } else {
        if let Some(parent) = config.db_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        Connection::open(&config.db_path).map_err(|e| e.to_string())?
    };

    conn.execute_batch(SCHEMA_SQL).map_err(|e| e.to_string())?;
    Ok(Arc::new(Mutex::new(conn)))
}

pub fn lock_conn(conn: &SharedConnection) -> Result<MutexGuard<'_, Connection>, String> {
    conn.lock().map_err(|e| e.to_string())
}

pub fn parse_utc(value: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| format!("Invalid RFC3339 timestamp '{value}': {e}"))
}

pub fn to_rusqlite_text_err(err: String) -> SqliteError {
    SqliteError::FromSqlConversionFailure(
        0,
        rusqlite::types::Type::Text,
        Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, err)),
    )
}

pub fn map_save_error(err: SqliteError, entity: &str, id: u32) -> String {
    if let SqliteError::SqliteFailure(ref code, _) = err {
        if code.code == ErrorCode::ConstraintViolation {
            return format!("{entity} with id {id} could not be saved ({err})");
        }
    }
    err.to_string()
}

pub fn ensure_rows_affected(rows: usize, entity: &str, id: u32) -> Result<(), String> {
    if rows == 0 {
        return Err(format!("{entity} with id {id} not found"));
    }
    Ok(())
}
