use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};

/// Tarea agendada en un día y franja horaria concretos.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ScheduledTask {
    pub id: Option<i64>,
    pub task_id: i64,
    pub scheduled_date: i64,
    pub start_hour: u8,
    pub start_minute: u8,
    pub end_hour: u8,
    pub end_minute: u8,
    pub is_completed: bool,
    pub is_skipped: bool,
    pub actual_start_ms: Option<i64>,
    pub actual_end_ms: Option<i64>,
    pub points_earned: i32,
    pub created_at: i64,
}

impl ScheduledTask {
    #[must_use]
    pub fn start_time_string(&self) -> String {
        format!("{:02}:{:02}", self.start_hour, self.start_minute)
    }

    #[must_use]
    pub fn end_time_string(&self) -> String {
        format!("{:02}:{:02}", self.end_hour, self.end_minute)
    }

    /// Duración en minutos; negativa si la franja termina antes de empezar.
    #[must_use]
    pub fn duration_minutes(&self) -> i32 {
        let start = i32::from(self.start_hour) * 60 + i32::from(self.start_minute);
        let end = i32::from(self.end_hour) * 60 + i32::from(self.end_minute);
        end - start
    }

    /// Valida la franja horaria antes de persistirla.
    pub fn validate(&self) -> CoreResult<()> {
        if self.start_hour > 23
            || self.end_hour > 23
            || self.start_minute > 59
            || self.end_minute > 59
        {
            return Err(CoreError::InvalidState(format!(
                "franja horaria inválida: {} - {}",
                self.start_time_string(),
                self.end_time_string()
            )));
        }
        if self.duration_minutes() <= 0 {
            return Err(CoreError::InvalidState(format!(
                "la franja debe durar más de 0 minutos: {} - {}",
                self.start_time_string(),
                self.end_time_string()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(start: (u8, u8), end: (u8, u8)) -> ScheduledTask {
        ScheduledTask {
            id: None,
            task_id: 1,
            scheduled_date: 0,
            start_hour: start.0,
            start_minute: start.1,
            end_hour: end.0,
            end_minute: end.1,
            is_completed: false,
            is_skipped: false,
            actual_start_ms: None,
            actual_end_ms: None,
            points_earned: 0,
            created_at: 0,
        }
    }

    #[test]
    fn duration_is_end_minus_start() {
        assert_eq!(sample((9, 30), (11, 0)).duration_minutes(), 90);
    }

    #[test]
    fn validate_rejects_inverted_ranges() {
        assert!(sample((11, 0), (9, 30)).validate().is_err());
    }

    #[test]
    fn validate_rejects_out_of_range_fields() {
        assert!(sample((24, 0), (25, 0)).validate().is_err());
        assert!(sample((9, 60), (10, 0)).validate().is_err());
    }
}
