use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::ScheduledTask;
use crate::error::{CoreError, CoreResult};
use crate::repository::get_u8;

pub struct ScheduledTaskRepository;

const COLUMNS: &str = "id, task_id, scheduled_date, start_hour, start_minute, end_hour, end_minute, \
    is_completed, is_skipped, actual_start_ms, actual_end_ms, points_earned, created_at";

impl ScheduledTaskRepository {
    pub fn list_by_date(conn: &Connection, date: i64) -> CoreResult<Vec<ScheduledTask>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM scheduled_tasks WHERE scheduled_date = ?1 \
                 ORDER BY start_hour, start_minute"
            ),
            [date],
        )
    }

    pub fn list_between(conn: &Connection, start: i64, end: i64) -> CoreResult<Vec<ScheduledTask>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM scheduled_tasks WHERE scheduled_date BETWEEN ?1 AND ?2 \
                 ORDER BY scheduled_date, start_hour, start_minute"
            ),
            [start, end],
        )
    }

    pub fn list_by_task(conn: &Connection, task_id: i64) -> CoreResult<Vec<ScheduledTask>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM scheduled_tasks WHERE task_id = ?1 ORDER BY scheduled_date DESC"
            ),
            [task_id],
        )
    }

    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<ScheduledTask>> {
        let sql = format!("SELECT {COLUMNS} FROM scheduled_tasks WHERE id = ?1");
        Ok(conn.query_row(&sql, [id], Self::map).optional()?)
    }

    pub fn get_at_time(
        conn: &Connection,
        date: i64,
        hour: u8,
        minute: u8,
    ) -> CoreResult<Option<ScheduledTask>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM scheduled_tasks \
             WHERE scheduled_date = ?1 AND start_hour = ?2 AND start_minute = ?3"
        );
        Ok(conn
            .query_row(
                &sql,
                params![date, i64::from(hour), i64::from(minute)],
                Self::map,
            )
            .optional()?)
    }

    /// Minutos de trabajo y descanso configurados en la tarea asociada.
    pub fn pomodoro_config(
        conn: &Connection,
        scheduled_task_id: i64,
    ) -> CoreResult<Option<(u32, u32)>> {
        Ok(conn
            .query_row(
                "SELECT t.pomodoro_work_minutes, t.pomodoro_break_minutes \
                 FROM scheduled_tasks s JOIN tasks t ON t.id = s.task_id WHERE s.id = ?1",
                [scheduled_task_id],
                |row| Ok((row.get::<_, i64>(0)? as u32, row.get::<_, i64>(1)? as u32)),
            )
            .optional()?)
    }

    pub fn insert(conn: &Connection, scheduled: &ScheduledTask) -> CoreResult<i64> {
        scheduled.validate()?;
        conn.execute(
            "INSERT INTO scheduled_tasks (task_id, scheduled_date, start_hour, start_minute, \
             end_hour, end_minute, is_completed, is_skipped, actual_start_ms, actual_end_ms, \
             points_earned, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                scheduled.task_id,
                scheduled.scheduled_date,
                i64::from(scheduled.start_hour),
                i64::from(scheduled.start_minute),
                i64::from(scheduled.end_hour),
                i64::from(scheduled.end_minute),
                scheduled.is_completed,
                scheduled.is_skipped,
                scheduled.actual_start_ms,
                scheduled.actual_end_ms,
                scheduled.points_earned,
                scheduled.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update(conn: &Connection, scheduled: &ScheduledTask) -> CoreResult<()> {
        scheduled.validate()?;
        let id = scheduled.id.ok_or_else(|| {
            CoreError::InvalidState("la tarea programada a actualizar no tiene id".into())
        })?;
        conn.execute(
            "UPDATE scheduled_tasks SET task_id = ?1, scheduled_date = ?2, start_hour = ?3, \
             start_minute = ?4, end_hour = ?5, end_minute = ?6, is_completed = ?7, \
             is_skipped = ?8, actual_start_ms = ?9, actual_end_ms = ?10, points_earned = ?11 \
             WHERE id = ?12",
            params![
                scheduled.task_id,
                scheduled.scheduled_date,
                i64::from(scheduled.start_hour),
                i64::from(scheduled.start_minute),
                i64::from(scheduled.end_hour),
                i64::from(scheduled.end_minute),
                scheduled.is_completed,
                scheduled.is_skipped,
                scheduled.actual_start_ms,
                scheduled.actual_end_ms,
                scheduled.points_earned,
                id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(conn: &Connection, id: i64) -> CoreResult<bool> {
        Ok(conn.execute("DELETE FROM scheduled_tasks WHERE id = ?1", [id])? > 0)
    }

    pub fn complete(
        conn: &Connection,
        id: i64,
        actual_start_ms: i64,
        actual_end_ms: i64,
        points_earned: i32,
    ) -> CoreResult<()> {
        conn.execute(
            "UPDATE scheduled_tasks SET is_completed = 1, actual_start_ms = ?1, \
             actual_end_ms = ?2, points_earned = ?3 WHERE id = ?4",
            params![actual_start_ms, actual_end_ms, points_earned, id],
        )?;
        Ok(())
    }

    pub fn skip(conn: &Connection, id: i64) -> CoreResult<()> {
        conn.execute(
            "UPDATE scheduled_tasks SET is_skipped = 1 WHERE id = ?1",
            [id],
        )?;
        Ok(())
    }

    pub fn completed_count_for_date(conn: &Connection, date: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM scheduled_tasks WHERE scheduled_date = ?1 AND is_completed = 1",
            [date],
            |row| row.get(0),
        )?)
    }

    pub fn total_count_for_date(conn: &Connection, date: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM scheduled_tasks WHERE scheduled_date = ?1",
            [date],
            |row| row.get(0),
        )?)
    }

    pub fn total_points_for_date(conn: &Connection, date: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(points_earned), 0) FROM scheduled_tasks WHERE scheduled_date = ?1",
            [date],
            |row| row.get(0),
        )?)
    }

    pub fn total_points_between(conn: &Connection, start: i64, end: i64) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COALESCE(SUM(points_earned), 0) FROM scheduled_tasks \
             WHERE scheduled_date BETWEEN ?1 AND ?2",
            [start, end],
            |row| row.get(0),
        )?)
    }

    fn query(
        conn: &Connection,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> CoreResult<Vec<ScheduledTask>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, Self::map)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<ScheduledTask> {
        Ok(ScheduledTask {
            id: Some(row.get(0)?),
            task_id: row.get(1)?,
            scheduled_date: row.get(2)?,
            start_hour: get_u8(row, 3)?,
            start_minute: get_u8(row, 4)?,
            end_hour: get_u8(row, 5)?,
            end_minute: get_u8(row, 6)?,
            is_completed: row.get(7)?,
            is_skipped: row.get(8)?,
            actual_start_ms: row.get(9)?,
            actual_end_ms: row.get(10)?,
            points_earned: row.get(11)?,
            created_at: row.get(12)?,
        })
    }
}
