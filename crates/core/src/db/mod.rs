//! Persistencia SQLite del núcleo.

mod migrations;

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, Transaction};

use crate::error::CoreResult;

/// Conexión SQLite compartida y serializada.
///
/// `rusqlite::Connection` es `Send` pero no `Sync`; el `Mutex` permite compartir
/// la base entre hilos (por ejemplo, el hilo de UI y el del servicio de alarmas).
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Abre (o crea) la base en disco, en modo WAL.
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        let conn = Connection::open(path)?;
        // WAL devuelve una fila con el modo resultante; por eso query_row.
        let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        Self::from_connection(conn)
    }

    /// Base en memoria, pensada para tests.
    pub fn open_in_memory() -> CoreResult<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> CoreResult<Self> {
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        migrations::migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Ejecuta una operación con acceso a la conexión.
    pub fn with_conn<T>(&self, f: impl FnOnce(&Connection) -> CoreResult<T>) -> CoreResult<T> {
        // Si un hilo anterior entró en pánico con el lock tomado, SQLite sigue
        // siendo consistente (las transacciones abiertas se revierten), así que
        // recuperamos la conexión en vez de propagar el pánico.
        let guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&guard)
    }

    /// Ejecuta una operación dentro de una transacción: se commitea si la
    /// función devuelve `Ok` y se revierte si devuelve `Err`.
    pub fn with_tx<T>(&self, f: impl FnOnce(&Transaction<'_>) -> CoreResult<T>) -> CoreResult<T> {
        let mut guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let tx = guard.transaction()?;
        let value = f(&tx)?;
        tx.commit()?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_apply_once() {
        let db = Database::open_in_memory().expect("db");
        let version = db
            .with_conn(|conn| {
                Ok(conn.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?)
            })
            .expect("version");
        assert_eq!(version, migrations::LATEST_VERSION as i64);
    }

    #[test]
    fn transaction_rolls_back_on_error() {
        let db = Database::open_in_memory().expect("db");
        let result = db.with_tx(|tx| {
            tx.execute(
                "INSERT INTO rewards (name, description, category, cost_points, icon_emoji, is_unlocked, purchased_at, created_at)
                 VALUES ('x', '', 'TIME', 1, '', 0, NULL, 0)",
                [],
            )?;
            Err::<(), _>(crate::CoreError::InvalidState("forzar rollback".into()))
        });
        assert!(result.is_err());
        let count = db
            .with_conn(|conn| {
                Ok(conn.query_row("SELECT COUNT(*) FROM rewards", [], |r| r.get::<_, i64>(0))?)
            })
            .expect("count");
        assert_eq!(count, 0);
    }
}
