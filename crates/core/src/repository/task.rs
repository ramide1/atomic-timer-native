use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::Task;
use crate::error::{CoreError, CoreResult};
use crate::repository::{get_f32, get_u32};

pub struct TaskRepository;

const COLUMNS: &str = "id, name, description, category, color_hex, emoji, pomodoro_work_minutes, \
    pomodoro_break_minutes, base_points, difficulty, is_active, created_at, updated_at";

impl TaskRepository {
    pub fn list_active(conn: &Connection) -> CoreResult<Vec<Task>> {
        Self::query(
            conn,
            &format!("SELECT {COLUMNS} FROM tasks WHERE is_active = 1 ORDER BY name ASC"),
            [],
        )
    }

    pub fn list_all(conn: &Connection) -> CoreResult<Vec<Task>> {
        Self::query(
            conn,
            &format!("SELECT {COLUMNS} FROM tasks ORDER BY name ASC"),
            [],
        )
    }

    pub fn list_by_category(conn: &Connection, category: &str) -> CoreResult<Vec<Task>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM tasks WHERE category = ?1 AND is_active = 1 ORDER BY name ASC"
            ),
            [category],
        )
    }

    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<Task>> {
        let sql = format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1");
        Ok(conn.query_row(&sql, [id], Self::map).optional()?)
    }

    pub fn insert(conn: &Connection, task: &Task) -> CoreResult<i64> {
        conn.execute(
            "INSERT INTO tasks (name, description, category, color_hex, emoji, \
             pomodoro_work_minutes, pomodoro_break_minutes, base_points, difficulty, \
             is_active, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                &task.name,
                &task.description,
                &task.category,
                &task.color_hex,
                &task.emoji,
                i64::from(task.pomodoro_work_minutes),
                i64::from(task.pomodoro_break_minutes),
                task.base_points,
                f64::from(task.difficulty),
                task.is_active,
                task.created_at,
                task.updated_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update(conn: &Connection, task: &Task) -> CoreResult<()> {
        let id = task
            .id
            .ok_or_else(|| CoreError::InvalidState("la tarea a actualizar no tiene id".into()))?;
        conn.execute(
            "UPDATE tasks SET name = ?1, description = ?2, category = ?3, color_hex = ?4, \
             emoji = ?5, pomodoro_work_minutes = ?6, pomodoro_break_minutes = ?7, \
             base_points = ?8, difficulty = ?9, is_active = ?10, updated_at = ?11 WHERE id = ?12",
            params![
                &task.name,
                &task.description,
                &task.category,
                &task.color_hex,
                &task.emoji,
                i64::from(task.pomodoro_work_minutes),
                i64::from(task.pomodoro_break_minutes),
                task.base_points,
                f64::from(task.difficulty),
                task.is_active,
                task.updated_at,
                id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(conn: &Connection, id: i64) -> CoreResult<bool> {
        Ok(conn.execute("DELETE FROM tasks WHERE id = ?1", [id])? > 0)
    }

    pub fn deactivate(conn: &Connection, id: i64, now: i64) -> CoreResult<()> {
        conn.execute(
            "UPDATE tasks SET is_active = 0, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    pub fn active_count(conn: &Connection) -> CoreResult<i64> {
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE is_active = 1",
            [],
            |row| row.get(0),
        )?)
    }

    fn query(conn: &Connection, sql: &str, params: impl rusqlite::Params) -> CoreResult<Vec<Task>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, Self::map)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<Task> {
        Ok(Task {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            description: row.get(2)?,
            category: row.get(3)?,
            color_hex: row.get(4)?,
            emoji: row.get(5)?,
            pomodoro_work_minutes: get_u32(row, 6)?,
            pomodoro_break_minutes: get_u32(row, 7)?,
            base_points: row.get(8)?,
            difficulty: get_f32(row, 9)?,
            is_active: row.get(10)?,
            created_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    }
}
