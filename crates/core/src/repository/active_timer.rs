use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::CoreResult;
use crate::timer::{ActiveTimer, Phase, TimerSnapshot, TimerState};

/// Fila única (`id = 1`) con el estado vivo del timer.
pub struct ActiveTimerRepository;

impl ActiveTimerRepository {
    pub fn load(conn: &Connection) -> CoreResult<Option<ActiveTimer>> {
        Ok(conn
            .query_row(
                "SELECT scheduled_task_id, started_at, phase, state, work_minutes, \
                 break_minutes, remaining_ms, total_ms, completed_pomodoros, total_work_ms, \
                 total_break_ms, last_tick_at FROM active_timer WHERE id = 1",
                [],
                Self::map,
            )
            .optional()?)
    }

    pub fn save(conn: &Connection, timer: &ActiveTimer) -> CoreResult<()> {
        let snapshot = &timer.snapshot;
        conn.execute(
            "INSERT INTO active_timer (id, scheduled_task_id, started_at, phase, state, \
             work_minutes, break_minutes, remaining_ms, total_ms, completed_pomodoros, \
             total_work_ms, total_break_ms, last_tick_at) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12) \
             ON CONFLICT(id) DO UPDATE SET scheduled_task_id = excluded.scheduled_task_id, \
             started_at = excluded.started_at, phase = excluded.phase, state = excluded.state, \
             work_minutes = excluded.work_minutes, break_minutes = excluded.break_minutes, \
             remaining_ms = excluded.remaining_ms, total_ms = excluded.total_ms, \
             completed_pomodoros = excluded.completed_pomodoros, \
             total_work_ms = excluded.total_work_ms, total_break_ms = excluded.total_break_ms, \
             last_tick_at = excluded.last_tick_at",
            params![
                timer.scheduled_task_id,
                timer.started_at,
                snapshot.phase.as_str(),
                snapshot.state.as_str(),
                i64::from(snapshot.work_minutes),
                i64::from(snapshot.break_minutes),
                snapshot.remaining_ms,
                snapshot.total_ms,
                i64::from(snapshot.completed_pomodoros),
                snapshot.total_work_ms,
                snapshot.total_break_ms,
                snapshot.last_tick_at,
            ],
        )?;
        Ok(())
    }

    pub fn clear(conn: &Connection) -> CoreResult<()> {
        conn.execute("DELETE FROM active_timer WHERE id = 1", [])?;
        Ok(())
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<ActiveTimer> {
        let raw_phase: String = row.get(2)?;
        let phase = Phase::parse(&raw_phase).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        let raw_state: String = row.get(3)?;
        let state = TimerState::parse(&raw_state).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(ActiveTimer {
            scheduled_task_id: row.get(0)?,
            started_at: row.get(1)?,
            snapshot: TimerSnapshot {
                phase,
                state,
                work_minutes: row.get::<_, i64>(4)? as u32,
                break_minutes: row.get::<_, i64>(5)? as u32,
                remaining_ms: row.get(6)?,
                total_ms: row.get(7)?,
                completed_pomodoros: row.get::<_, i64>(8)? as u32,
                total_work_ms: row.get(9)?,
                total_break_ms: row.get(10)?,
                last_tick_at: row.get(11)?,
            },
        })
    }
}
