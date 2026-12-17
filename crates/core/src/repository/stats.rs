use rusqlite::Connection;

use crate::domain::DailyStats;
use crate::error::CoreResult;

/// Agrega el día en una sola consulta por fuente.
///
/// `date` identifica el día en `scheduled_tasks.scheduled_date`; `day_start` y
/// `day_end` son los límites en milisegundos para las sesiones de pomodoro.
pub fn daily_stats(
    conn: &Connection,
    date: i64,
    day_start: i64,
    day_end: i64,
) -> CoreResult<DailyStats> {
    let (total, completed, skipped, points) = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(is_completed), 0), COALESCE(SUM(is_skipped), 0), \
         COALESCE(SUM(points_earned), 0) FROM scheduled_tasks WHERE scheduled_date = ?1",
        [date],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        },
    )?;

    let (work_ms, pomodoros) = conn.query_row(
        "SELECT COALESCE(SUM(actual_work_ms), 0), COALESCE(SUM(completed_pomodoros), 0) \
         FROM pomodoro_sessions WHERE is_completed = 1 AND started_at BETWEEN ?1 AND ?2",
        [day_start, day_end],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
    )?;

    Ok(DailyStats {
        date,
        total_scheduled: total as u32,
        completed: completed as u32,
        skipped: skipped as u32,
        points_earned: points as i32,
        total_work_ms: work_ms,
        completed_pomodoros: pomodoros as u32,
    })
}
