use serde::{Deserialize, Serialize};

/// Sesión de pomodoro: historial de trabajo y descanso acumulados.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PomodoroSession {
    pub id: Option<i64>,
    pub scheduled_task_id: i64,
    pub work_minutes_configured: u32,
    pub break_minutes_configured: u32,
    pub actual_work_ms: i64,
    pub actual_break_ms: i64,
    pub completed_pomodoros: u32,
    pub is_completed: bool,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

impl PomodoroSession {
    #[must_use]
    pub fn actual_work_minutes(&self) -> i64 {
        self.actual_work_ms / 60_000
    }

    #[must_use]
    pub fn actual_break_minutes(&self) -> i64 {
        self.actual_break_ms / 60_000
    }
}
