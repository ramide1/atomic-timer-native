use rusqlite::Connection;

use crate::error::CoreResult;

/// Versión de esquema actual (se guarda en `PRAGMA user_version`).
pub const LATEST_VERSION: usize = MIGRATIONS.len();

/// Migraciones incrementales: la posición `i` (0-based) lleva el esquema a la
/// versión `i + 1`. Nunca se edita una migración ya publicada: se agrega una nueva.
const MIGRATIONS: &[&str] = &[
    // v1: esquema inicial.
    r#"
    CREATE TABLE tasks (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        description TEXT NOT NULL DEFAULT '',
        category TEXT NOT NULL DEFAULT '',
        color_hex TEXT NOT NULL DEFAULT '#FF6D3A',
        emoji TEXT NOT NULL DEFAULT '',
        pomodoro_work_minutes INTEGER NOT NULL DEFAULT 25,
        pomodoro_break_minutes INTEGER NOT NULL DEFAULT 5,
        base_points INTEGER NOT NULL DEFAULT 10,
        difficulty REAL NOT NULL DEFAULT 1.0,
        is_active INTEGER NOT NULL DEFAULT 1,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE TABLE scheduled_tasks (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        scheduled_date INTEGER NOT NULL,
        start_hour INTEGER NOT NULL,
        start_minute INTEGER NOT NULL,
        end_hour INTEGER NOT NULL,
        end_minute INTEGER NOT NULL,
        is_completed INTEGER NOT NULL DEFAULT 0,
        is_skipped INTEGER NOT NULL DEFAULT 0,
        actual_start_ms INTEGER,
        actual_end_ms INTEGER,
        points_earned INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL
    );
    CREATE INDEX idx_scheduled_tasks_task_id ON scheduled_tasks(task_id);
    CREATE INDEX idx_scheduled_tasks_date ON scheduled_tasks(scheduled_date);

    CREATE TABLE pomodoro_sessions (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        scheduled_task_id INTEGER NOT NULL REFERENCES scheduled_tasks(id) ON DELETE CASCADE,
        work_minutes_configured INTEGER NOT NULL,
        break_minutes_configured INTEGER NOT NULL,
        actual_work_ms INTEGER NOT NULL DEFAULT 0,
        actual_break_ms INTEGER NOT NULL DEFAULT 0,
        completed_pomodoros INTEGER NOT NULL DEFAULT 0,
        is_completed INTEGER NOT NULL DEFAULT 0,
        started_at INTEGER NOT NULL,
        ended_at INTEGER
    );
    CREATE INDEX idx_pomodoro_sessions_scheduled_task_id ON pomodoro_sessions(scheduled_task_id);

    CREATE TABLE points_transactions (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        amount INTEGER NOT NULL,
        type TEXT NOT NULL,
        description TEXT NOT NULL,
        related_task_id INTEGER,
        related_scheduled_task_id INTEGER,
        created_at INTEGER NOT NULL
    );
    CREATE INDEX idx_points_transactions_created_at ON points_transactions(created_at);

    CREATE TABLE rewards (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        description TEXT NOT NULL,
        category TEXT NOT NULL,
        cost_points INTEGER NOT NULL,
        icon_emoji TEXT NOT NULL DEFAULT '',
        is_unlocked INTEGER NOT NULL DEFAULT 0,
        purchased_at INTEGER,
        created_at INTEGER NOT NULL
    );

    -- Estado vivo del timer: una sola fila, para poder recuperarlo tras
    -- reiniciar el proceso o el teléfono.
    CREATE TABLE active_timer (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        scheduled_task_id INTEGER NOT NULL REFERENCES scheduled_tasks(id) ON DELETE CASCADE,
        started_at INTEGER NOT NULL,
        phase TEXT NOT NULL,
        state TEXT NOT NULL,
        work_minutes INTEGER NOT NULL,
        break_minutes INTEGER NOT NULL,
        remaining_ms INTEGER NOT NULL,
        total_ms INTEGER NOT NULL,
        completed_pomodoros INTEGER NOT NULL DEFAULT 0,
        total_work_ms INTEGER NOT NULL DEFAULT 0,
        total_break_ms INTEGER NOT NULL DEFAULT 0,
        last_tick_at INTEGER
    );
    "#,
    // v2: preferencias de la app (tema, acento, etc.).
    r#"
    CREATE TABLE settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    "#,
];

/// Lleva el esquema a la última versión aplicando solo las migraciones pendientes.
pub fn migrate(conn: &Connection) -> CoreResult<()> {
    let current: usize =
        conn.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? as usize;
    if current >= LATEST_VERSION {
        return Ok(());
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let version = index + 1;
        let script = format!("BEGIN;\n{sql}\nPRAGMA user_version = {version};\nCOMMIT;");
        conn.execute_batch(&script)?;
    }
    Ok(())
}
