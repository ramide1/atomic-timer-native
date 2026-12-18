use serde::{Deserialize, Serialize};

/// Estadísticas agregadas de un día.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq)]
pub struct DailyStats {
    pub date: i64,
    pub total_scheduled: u32,
    pub completed: u32,
    pub skipped: u32,
    pub points_earned: i32,
    pub total_work_ms: i64,
    pub completed_pomodoros: u32,
}

impl DailyStats {
    #[must_use]
    pub fn completion_rate(&self) -> f32 {
        if self.total_scheduled > 0 {
            self.completed as f32 / self.total_scheduled as f32
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn total_work_hours(&self) -> f32 {
        self.total_work_ms as f32 / 3_600_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_rate_handles_empty_day() {
        assert_eq!(DailyStats::default().completion_rate(), 0.0);
    }

    #[test]
    fn completion_rate_is_a_fraction() {
        let stats = DailyStats {
            total_scheduled: 4,
            completed: 1,
            ..DailyStats::default()
        };
        assert!((stats.completion_rate() - 0.25).abs() < f32::EPSILON);
    }
}
