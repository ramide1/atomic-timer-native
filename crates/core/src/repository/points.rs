use rusqlite::{Connection, Row, params};

use crate::domain::{PointsTransaction, TransactionType};
use crate::error::CoreResult;

pub struct PointsRepository;

const COLUMNS: &str =
    "id, amount, type, description, related_task_id, related_scheduled_task_id, created_at";

impl PointsRepository {
    pub fn list_all(conn: &Connection) -> CoreResult<Vec<PointsTransaction>> {
        Self::query(
            conn,
            &format!("SELECT {COLUMNS} FROM points_transactions ORDER BY created_at DESC"),
            [],
        )
    }

    pub fn list_by_type(
        conn: &Connection,
        kind: TransactionType,
    ) -> CoreResult<Vec<PointsTransaction>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM points_transactions WHERE type = ?1 ORDER BY created_at DESC"
            ),
            [kind.as_str()],
        )
    }

    pub fn list_between(
        conn: &Connection,
        start: i64,
        end: i64,
    ) -> CoreResult<Vec<PointsTransaction>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM points_transactions \
                 WHERE created_at BETWEEN ?1 AND ?2 ORDER BY created_at DESC"
            ),
            [start, end],
        )
    }

    pub fn insert(conn: &Connection, transaction: &PointsTransaction) -> CoreResult<i64> {
        conn.execute(
            "INSERT INTO points_transactions (amount, type, description, related_task_id, \
             related_scheduled_task_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                transaction.amount,
                transaction.kind.as_str(),
                &transaction.description,
                transaction.related_task_id,
                transaction.related_scheduled_task_id,
                transaction.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn total(conn: &Connection) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM points_transactions",
            [],
            |row| row.get(0),
        )?)
    }

    pub fn total_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM points_transactions \
             WHERE created_at BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    pub fn total_for_scheduled_task(conn: &Connection, scheduled_task_id: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM points_transactions \
             WHERE related_scheduled_task_id = ?1",
            [scheduled_task_id],
            |row| row.get(0),
        )?)
    }

    pub fn earned_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM points_transactions \
             WHERE type = 'earned' AND created_at BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    /// Gasto total en el rango, expresado en positivo.
    pub fn spent_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(-SUM(amount), 0) FROM points_transactions \
             WHERE type = 'spent' AND created_at BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    fn query(
        conn: &Connection,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> CoreResult<Vec<PointsTransaction>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, Self::map)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<PointsTransaction> {
        let raw_type: String = row.get(2)?;
        let kind = TransactionType::parse(&raw_type).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                format!("tipo de transacción desconocido: {raw_type}").into(),
            )
        })?;
        Ok(PointsTransaction {
            id: Some(row.get(0)?),
            amount: row.get(1)?,
            kind,
            description: row.get(3)?,
            related_task_id: row.get(4)?,
            related_scheduled_task_id: row.get(5)?,
            created_at: row.get(6)?,
        })
    }
}
