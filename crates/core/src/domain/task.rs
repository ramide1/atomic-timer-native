use serde::{Deserialize, Serialize};

/// Tarea configurable: plantilla a partir de la cual se programan sesiones.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Task {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub category: String,
    pub color_hex: String,
    pub emoji: String,
    pub pomodoro_work_minutes: u32,
    pub pomodoro_break_minutes: u32,
    pub base_points: i32,
    pub difficulty: f32,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Task {
    pub const DEFAULT_COLOR: &'static str = "#FF6D3A";
    pub const DEFAULT_WORK_MINUTES: u32 = 25;
    pub const DEFAULT_BREAK_MINUTES: u32 = 5;
    pub const DEFAULT_BASE_POINTS: i32 = 10;

    #[must_use]
    pub fn new(name: impl Into<String>, now: i64) -> Self {
        Self {
            id: None,
            name: name.into(),
            description: String::new(),
            category: String::new(),
            color_hex: Self::DEFAULT_COLOR.to_string(),
            emoji: String::new(),
            pomodoro_work_minutes: Self::DEFAULT_WORK_MINUTES,
            pomodoro_break_minutes: Self::DEFAULT_BREAK_MINUTES,
            base_points: Self::DEFAULT_BASE_POINTS,
            difficulty: 1.0,
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }
}
