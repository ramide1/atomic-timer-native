//! Repositorios: mapeo entre modelos de dominio y SQLite.

pub mod active_timer;
pub mod points;
pub mod pomodoro;
pub mod reward;
pub mod scheduled_task;
pub mod settings;
pub mod stats;
pub mod task;

use rusqlite::Row;

pub(crate) fn get_u32(row: &Row<'_>, index: usize) -> rusqlite::Result<u32> {
    Ok(row.get::<_, i64>(index)? as u32)
}

pub(crate) fn get_u8(row: &Row<'_>, index: usize) -> rusqlite::Result<u8> {
    Ok(row.get::<_, i64>(index)? as u8)
}

pub(crate) fn get_f32(row: &Row<'_>, index: usize) -> rusqlite::Result<f32> {
    Ok(row.get::<_, f64>(index)? as f32)
}
