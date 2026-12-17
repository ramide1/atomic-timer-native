use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::PomodoroSession;
use crate::error::{CoreError, CoreResult};

pub struct PomodoroRepository;

const COLUMNS: &str = "id, scheduled_task_id, work_minutes_configured, break_minutes_configured, \
    actual_work_ms, actual_break_ms, completed_pomodoros, is_completed, started_at, ended_at";

impl PomodoroRepository {
    pub fn list_by_scheduled_task(
        conn: &Connection,
        scheduled_task_id: i64,
    ) -> CoreResult<Vec<PomodoroSession>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM pomodoro_sessions WHERE scheduled_task_id = ?1 \
                 ORDER BY started_at DESC"
            ),
            [scheduled_task_id],
        )
    }

    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<PomodoroSession>> {
        let sql = format!("SELECT {COLUMNS} FROM pomodoro_sessions WHERE id = ?1");
        Ok(conn.query_row(&sql, [id], Self::map).optional()?)
    }

    pub fn insert(conn: &Connection, session: &PomodoroSession) -> CoreResult<i64> {
        conn.execute(
            "INSERT INTO pomodoro_sessions (scheduled_task_id, work_minutes_configured, \
             break_minutes_configured, actual_work_ms, actual_break_ms, completed_pomodoros, \
             is_completed, started_at, ended_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                session.scheduled_task_id,
                i64::from(session.work_minutes_configured),
                i64::from(session.break_minutes_configured),
                session.actual_work_ms,
                session.actual_break_ms,
                i64::from(session.completed_pomodoros),
                session.is_completed,
                session.started_at,
                session.ended_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_progress(
        conn: &Connection,
        id: i64,
        actual_work_ms: i64,
        actual_break_ms: i64,
        completed_pomodoros: u32,
    ) -> CoreResult<()> {
        conn.execute(
            "UPDATE pomodoro_sessions SET actual_work_ms = ?1, actual_break_ms = ?2, \
             completed_pomodoros = ?3 WHERE id = ?4",
            params![
                actual_work_ms,
                actual_break_ms,
                i64::from(completed_pomodoros),
                id
            ],
        )?;
        Ok(())
    }

    pub fn complete(conn: &Connection, id: i64, ended_at: i64) -> CoreResult<()> {
        conn.execute(
            "UPDATE pomodoro_sessions SET is_completed = 1, ended_at = ?1 WHERE id = ?2",
            params![ended_at, id],
        )?;
        Ok(())
    }

    pub fn require(conn: &Connection, id: i64) -> CoreResult<PomodoroSession> {
        Self::get(conn, id)?.ok_or(CoreError::NotFound {
            entity: "pomodoro_session",
            id,
        })
    }

    pub fn total_work_ms_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(actual_work_ms), 0) FROM pomodoro_sessions \
             WHERE is_completed = 1 AND started_at BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    pub fn total_pomodoros_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(completed_pomodoros), 0) FROM pomodoro_sessions \
             WHERE is_completed = 1 AND started_at BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    fn query(
        conn: &Connection,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> CoreResult<Vec<PomodoroSession>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, Self::map)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<PomodoroSession> {
        Ok(PomodoroSession {
            id: Some(row.get(0)?),
            scheduled_task_id: row.get(1)?,
            work_minutes_configured: row.get::<_, i64>(2)? as u32,
            break_minutes_configured: row.get::<_, i64>(3)? as u32,
            actual_work_ms: row.get(4)?,
            actual_break_ms: row.get(5)?,
            completed_pomodoros: row.get::<_, i64>(6)? as u32,
            is_completed: row.get(7)?,
            started_at: row.get(8)?,
            ended_at: row.get(9)?,
        })
    }
}
