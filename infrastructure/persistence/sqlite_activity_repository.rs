use rusqlite::{params, OptionalExtension, Row};

use crate::domain::entities::activity::Activity;
use crate::domain::repositories::activity_repository::ActivityRepository;
use crate::infrastructure::persistence::sqlite_connection::{
    ensure_rows_affected, lock_conn, map_save_error, parse_utc, to_rusqlite_text_err,
    SharedConnection,
};

pub struct SqliteActivityRepository {
    conn: SharedConnection,
}

impl SqliteActivityRepository {
    pub fn new(conn: SharedConnection) -> Self {
        Self { conn }
    }

    fn map_row(row: &Row<'_>) -> rusqlite::Result<Activity> {
        let created_at_str: String = row.get(4)?;
        let created_at = parse_utc(&created_at_str).map_err(to_rusqlite_text_err)?;
        Activity::make(
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            created_at,
        )
        .map_err(to_rusqlite_text_err)
    }
}

impl ActivityRepository for SqliteActivityRepository {
    fn save(&self, activity: &Activity) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        conn.execute(
            "INSERT INTO activities (id, client_id, activity_type, description, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                activity.id,
                activity.client_id,
                activity.activity_type,
                activity.description,
                activity.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| map_save_error(e, "Activity", activity.id))?;
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Activity>, String> {
        let conn = lock_conn(&self.conn)?;
        conn.query_row(
            "SELECT id, client_id, activity_type, description, created_at
             FROM activities WHERE id = ?1",
            params![id],
            Self::map_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    fn find_all(&self) -> Result<Vec<Activity>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, client_id, activity_type, description, created_at
                 FROM activities ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Activity>, String> {
        let conn = lock_conn(&self.conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, client_id, activity_type, description, created_at
                 FROM activities WHERE client_id = ?1 ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![client_id], Self::map_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn update(&self, activity: &Activity) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute(
                "UPDATE activities
                 SET client_id = ?2, activity_type = ?3, description = ?4, created_at = ?5
                 WHERE id = ?1",
                params![
                    activity.id,
                    activity.client_id,
                    activity.activity_type,
                    activity.description,
                    activity.created_at.to_rfc3339(),
                ],
            )
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Activity", activity.id)
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let conn = lock_conn(&self.conn)?;
        let rows = conn
            .execute("DELETE FROM activities WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        ensure_rows_affected(rows, "Activity", id)
    }
}
