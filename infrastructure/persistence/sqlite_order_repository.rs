use rusqlite::{params, OptionalExtension, Row};

use crate::domain::entities::order::Order;
use crate::domain::repositories::order_repository::OrderRepository;
use crate::infrastructure::persistence::sqlite_connection::{
    ensure_rows_affected, lock_conn, map_save_error, parse_utc, to_rusqlite_text_err,
    SharedConnection,
};

pub struct SqliteOrderRepository {
    conn: SharedConnection,
}

impl SqliteOrderRepository {
    pub fn new(conn: SharedConnection) -> Self {
        Self { conn }
    }

    fn map_row(row: &Row<'_>) -> rusqlite::Result<Order> {
        let created_at_str: String = row.get(6)?;
        let due_date_str: String = row.get(7)?;
        let created_at = parse_utc(&created_at_str).map_err(to_rusqlite_text_err)?;
        let due_date = parse_utc(&due_date_str).map_err(to_rusqlite_text_err)?;
        let status_int: i64 = row.get(5)?;
        let amount_i64: i64 = row.get(4)?;
        Ok(Order::new(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            amount_i64.max(0) as u64,
            status_int != 0,
            created_at,
            due_date,
        ))
    }
}

impl OrderRepository for SqliteOrderRepository {
    fn save(&self, order: &Order) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        conn.execute(
            "INSERT INTO orders (id, client_id, service, description, total_amount, status, created_at, due_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                order.id,
                order.client_id,
                order.service,
                order.description,
                order.total_amount as i64,
                if order.status { 1 } else { 0 },
                order.created_at.to_rfc3339(),
                order.due_date.to_rfc3339(),
            ],
        )
        .map_err(|e| map_save_error(e, "Order", order.id))?;
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Order>, String> {
        let conn = lock_conn(&self.conn)?;
        conn.query_row(
            "SELECT id, client_id, service, description, total_amount, status, created_at, due_date
             FROM orders WHERE id = ?1",
            params![id],
            Self::map_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    fn find_all(&self) -> Result<Vec<Order>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, client_id, service, description, total_amount, status, created_at, due_date
                 FROM orders ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Order>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, client_id, service, description, total_amount, status, created_at, due_date
                 FROM orders WHERE client_id = ?1 ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![client_id], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn update(&self, order: &Order) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute(
                "UPDATE orders
                 SET client_id = ?2, service = ?3, description = ?4, total_amount = ?5, status = ?6, created_at = ?7, due_date = ?8
                 WHERE id = ?1",
                params![
                    order.id,
                    order.client_id,
                    order.service,
                    order.description,
                    order.total_amount as i64,
                    if order.status { 1 } else { 0 },
                    order.created_at.to_rfc3339(),
                    order.due_date.to_rfc3339(),
                ],
            )
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Order", order.id)
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute("DELETE FROM orders WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Order", id)
    }
}
