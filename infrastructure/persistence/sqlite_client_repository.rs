use rusqlite::{params, OptionalExtension, Row};

use crate::domain::entities::client::Client;
use crate::domain::repositories::client_repository::ClientRepository;
use crate::infrastructure::persistence::sqlite_connection::{
    ensure_rows_affected, lock_conn, map_save_error, parse_utc, to_rusqlite_text_err,
    SharedConnection,
};

pub struct SqliteClientRepository {
    conn: SharedConnection,
}

impl SqliteClientRepository {
    pub fn new(conn: SharedConnection) -> Self {
        Self { conn }
    }

    fn map_row(row: &Row<'_>) -> rusqlite::Result<Client> {
        let created_at_str: String = row.get(6)?;
        let created_at = parse_utc(&created_at_str).map_err(to_rusqlite_text_err)?;
        let status_int: i64 = row.get(5)?;
        Ok(Client::new(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            status_int != 0,
            created_at,
        ))
    }
}

impl ClientRepository for SqliteClientRepository {
    fn save(&self, client: &Client) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        conn.execute(
            "INSERT INTO clients (id, name, phone, email, company, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                client.id,
                client.name,
                client.phone,
                client.email,
                client.company,
                if client.status { 1 } else { 0 },
                client.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| map_save_error(e, "Client", client.id))?;
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Client>, String> {
        let conn = lock_conn(&self.conn)?;
        conn.query_row(
            "SELECT id, name, phone, email, company, status, created_at
             FROM clients WHERE id = ?1",
            params![id],
            Self::map_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    fn find_all(&self) -> Result<Vec<Client>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, phone, email, company, status, created_at
                 FROM clients ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn update(&self, client: &Client) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute(
                "UPDATE clients
                 SET name = ?2, phone = ?3, email = ?4, company = ?5, status = ?6, created_at = ?7
                 WHERE id = ?1",
                params![
                    client.id,
                    client.name,
                    client.phone,
                    client.email,
                    client.company,
                    if client.status { 1 } else { 0 },
                    client.created_at.to_rfc3339(),
                ],
            )
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Client", client.id)
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute("DELETE FROM clients WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Client", id)
    }
}
