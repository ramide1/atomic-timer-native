use rusqlite::{Connection, OptionalExtension, params};

use crate::error::CoreResult;

/// Preferencias clave-valor de la app.
pub struct SettingsRepository;

impl SettingsRepository {
    pub fn get(conn: &Connection, key: &str) -> CoreResult<Option<String>> {
        Ok(conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn set(conn: &Connection, key: &str, value: &str) -> CoreResult<()> {
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_int(conn: &Connection, key: &str) -> CoreResult<Option<i64>> {
        Ok(Self::get(conn, key)?.and_then(|value| value.parse().ok()))
    }

    pub fn set_int(conn: &Connection, key: &str, value: i64) -> CoreResult<()> {
        Self::set(conn, key, &value.to_string())
    }
}
