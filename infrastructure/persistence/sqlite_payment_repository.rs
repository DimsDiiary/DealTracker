use rusqlite::{params, OptionalExtension, Row};

use crate::domain::entities::payment::Payment;
use crate::domain::repositories::payment_repository::PaymentRepository;
use crate::infrastructure::persistence::sqlite_connection::{
    ensure_rows_affected, lock_conn, map_save_error, parse_utc, to_rusqlite_text_err,
    SharedConnection,
};

pub struct SqlitePaymentRepository {
    conn: SharedConnection,
}

impl SqlitePaymentRepository {
    pub fn new(conn: SharedConnection) -> Self {
        Self { conn }
    }

    fn map_row(row: &Row<'_>) -> rusqlite::Result<Payment> {
        let payment_at_str: String = row.get(4)?;
        let payment_at = parse_utc(&payment_at_str).map_err(to_rusqlite_text_err)?;
        let amount_i64: i64 = row.get(2)?;
        Payment::make(
            row.get(0)?,
            row.get(1)?,
            amount_i64.max(0) as u64,
            row.get(3)?,
            payment_at,
            row.get(5)?,
        )
        .map_err(to_rusqlite_text_err)
    }
}

impl PaymentRepository for SqlitePaymentRepository {
    fn save(&self, payment: &Payment) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        conn.execute(
            "INSERT INTO payments (id, order_id, amount, payment_method, payment_at, reference)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                payment.id,
                payment.order_id,
                payment.amount as i64,
                payment.payment_method,
                payment.payment_at.to_rfc3339(),
                payment.reference,
            ],
        )
        .map_err(|e| map_save_error(e, "Payment", payment.id))?;
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Payment>, String> {
        let conn = lock_conn(&self.conn)?;
        conn.query_row(
            "SELECT id, order_id, amount, payment_method, payment_at, reference
             FROM payments WHERE id = ?1",
            params![id],
            Self::map_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    fn find_all(&self) -> Result<Vec<Payment>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, order_id, amount, payment_method, payment_at, reference
                 FROM payments ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn find_by_order_id(&self, order_id: u32) -> Result<Vec<Payment>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, order_id, amount, payment_method, payment_at, reference
                 FROM payments WHERE order_id = ?1 ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![order_id], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn update(&self, payment: &Payment) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute(
                "UPDATE payments
                 SET order_id = ?2, amount = ?3, payment_method = ?4, payment_at = ?5, reference = ?6
                 WHERE id = ?1",
                params![
                    payment.id,
                    payment.order_id,
                    payment.amount as i64,
                    payment.payment_method,
                    payment.payment_at.to_rfc3339(),
                    payment.reference,
                ],
            )
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Payment", payment.id)
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute("DELETE FROM payments WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Payment", id)
    }
}
