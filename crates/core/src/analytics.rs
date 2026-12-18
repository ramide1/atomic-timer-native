//! Análisis local de productividad: agregados y recomendaciones heurísticas.
//!
//! No depende de Android ni de red. El LLM opcional (en la app Kotlin) recibe
//! este mismo reporte como contexto.

use std::collections::BTreeSet;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::CoreResult;

/// Trabajo acumulado en una hora del día (0-23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HourBucket {
    pub hour: u8,
    pub work_ms: i64,
}

/// Resumen de productividad de un período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub period_start: i64,
    pub period_end: i64,
    pub scheduled_total: u32,
    pub scheduled_completed: u32,
    pub scheduled_skipped: u32,
    pub completion_rate: f32,
    pub pomodoros_completed: u32,
    pub work_ms: i64,
    pub work_minutes: i64,
    pub points_earned: i32,
    pub active_days: u32,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub best_hour: Option<u8>,
    pub sessions_by_hour: Vec<HourBucket>,
    pub recommendations: Vec<String>,
}

const DAY_MS: i64 = 86_400_000;

/// Calcula el reporte del período indicado.
///
/// `utc_offset_minutes` es el huso horario local del usuario (por ejemplo -180
/// para UTC-3), necesario para agrupar sesiones por hora y por día.
/// `now` permite calcular la racha vigente de forma determinista.
pub fn analyze(
    conn: &Connection,
    period_start: i64,
    period_end: i64,
    utc_offset_minutes: i32,
    now: i64,
) -> CoreResult<AnalysisReport> {
    let offset_ms = i64::from(utc_offset_minutes) * 60_000;

    let (scheduled_total, scheduled_completed, scheduled_skipped): (i64, i64, i64) = conn
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(is_completed), 0), COALESCE(SUM(is_skipped), 0) \
             FROM scheduled_tasks WHERE scheduled_date BETWEEN ?1 AND ?2",
            [period_start, period_end],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

    let (work_ms, pomodoros_completed): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(actual_work_ms), 0), COALESCE(SUM(completed_pomodoros), 0) \
         FROM pomodoro_sessions WHERE is_completed = 1 AND started_at BETWEEN ?1 AND ?2",
        [period_start, period_end],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let points_earned: i64 = conn.query_row(
        "SELECT COALESCE(SUM(amount), 0) FROM points_transactions \
         WHERE amount > 0 AND created_at BETWEEN ?1 AND ?2",
        [period_start, period_end],
        |row| row.get(0),
    )?;

    let mut buckets = [0_i64; 24];
    let mut active_days: BTreeSet<i64> = BTreeSet::new();
    {
        let mut stmt = conn.prepare(
            "SELECT started_at, actual_work_ms FROM pomodoro_sessions \
             WHERE is_completed = 1 AND started_at BETWEEN ?1 AND ?2",
        )?;
        let rows = stmt.query_map([period_start, period_end], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (started_at, work) = row?;
            let local = started_at + offset_ms;
            let hour = local.div_euclid(3_600_000).rem_euclid(24) as usize;
            buckets[hour] += work;
            active_days.insert(local.div_euclid(DAY_MS));
        }
    }
    {
        let mut stmt = conn.prepare(
            "SELECT scheduled_date FROM scheduled_tasks \
             WHERE scheduled_date BETWEEN ?1 AND ?2 AND (is_completed = 1 OR is_skipped = 1)",
        )?;
        let rows = stmt.query_map([period_start, period_end], |row| row.get::<_, i64>(0))?;
        for row in rows {
            active_days.insert((row? + offset_ms).div_euclid(DAY_MS));
        }
    }

    let sessions_by_hour: Vec<HourBucket> = buckets
        .iter()
        .enumerate()
        .filter(|(_, work)| **work > 0)
        .map(|(hour, work)| HourBucket {
            hour: hour as u8,
            work_ms: *work,
        })
        .collect();
    let best_hour = sessions_by_hour
        .iter()
        .max_by_key(|bucket| bucket.work_ms)
        .map(|bucket| bucket.hour);

    let (current_streak, longest_streak) =
        streaks(&active_days, (now + offset_ms).div_euclid(DAY_MS));

    let completion_rate = if scheduled_total > 0 {
        scheduled_completed as f32 / scheduled_total as f32
    } else {
        0.0
    };

    let report = AnalysisReport {
        period_start,
        period_end,
        scheduled_total: scheduled_total as u32,
        scheduled_completed: scheduled_completed as u32,
        scheduled_skipped: scheduled_skipped as u32,
        completion_rate,
        pomodoros_completed: pomodoros_completed as u32,
        work_ms,
        work_minutes: work_ms / 60_000,
        points_earned: points_earned as i32,
        active_days: active_days.len() as u32,
        current_streak,
        longest_streak,
        best_hour,
        sessions_by_hour,
        recommendations: Vec::new(),
    };
    Ok(report.with_recommendations())
}

impl AnalysisReport {
    /// Agrega recomendaciones heurísticas en español a partir de las métricas.
    #[must_use]
    pub fn with_recommendations(mut self) -> Self {
        let mut tips: Vec<String> = Vec::new();

        if self.pomodoro_count() == 0 && self.scheduled_total == 0 {
            tips.push(
                "Sin actividad en el período: programá una tarea y arrancá un pomodoro de 25 minutos."
                    .into(),
            );
        } else {
            if self.scheduled_total >= 3 && self.completion_rate < 0.5 {
                tips.push(
                    "Completaste menos de la mitad de lo programado: probá menos tareas por día o bloques más cortos."
                        .into(),
                );
            }
            if self.scheduled_total >= 3 && self.completion_rate >= 0.8 {
                tips.push(
                    "Muy buenos cumplimientos: podés subir la dificultad o sumar una tarea más."
                        .into(),
                );
            }
            if self.pomodoro_count() == 0 {
                tips.push(
                    "No completaste pomodoros: empezá con un bloque corto para mantener el impulso."
                        .into(),
                );
            }
            if self.scheduled_skipped > self.scheduled_completed {
                tips.push(
                    "Salteás más de lo que completás: revisá si estás sobre-agendando tu día."
                        .into(),
                );
            }
            let average = self.average_pomodoro_minutes();
            if average >= 50 {
                tips.push(
                    "Tus bloques son largos (prom. > 50 min): considerá descansos más frecuentes."
                        .into(),
                );
            }
            if let Some(hour) = self.best_hour {
                tips.push(format!(
                    "Tu hora más productiva es alrededor de las {hour:02}:00: reservala para la tarea más difícil."
                ));
            }
            if self.current_streak >= 3 {
                tips.push(format!(
                    "Racha de {} días: mantenela, es lo que más pesa en el largo plazo.",
                    self.current_streak
                ));
            }
            if self.completion_rate >= 0.5 && self.completion_rate < 0.8 && self.scheduled_total > 0
            {
                tips.push(
                    "Vas bien: cerrá el día completando lo pendiente para llegar al 80% de cumplimiento."
                        .into(),
                );
            }
        }

        if tips.is_empty() {
            tips.push("Seguí registrando pomodoros para generar recomendaciones.".into());
        }
        self.recommendations = tips;
        self
    }

    #[must_use]
    fn pomodoro_count(&self) -> u32 {
        self.pomodoros_completed
    }

    #[must_use]
    fn average_pomodoro_minutes(&self) -> i64 {
        self.work_ms / i64::from(self.pomodoros_completed.max(1)) / 60_000
    }
}

/// Racha actual (terminando hoy o ayer) y racha más larga.
fn streaks(active_days: &BTreeSet<i64>, today: i64) -> (u32, u32) {
    if active_days.is_empty() {
        return (0, 0);
    }

    let mut longest = 0u32;
    let mut run = 0u32;
    let mut previous: Option<i64> = None;
    for day in active_days {
        run = match previous {
            Some(prev) if *day == prev + 1 => run + 1,
            _ => 1,
        };
        longest = longest.max(run);
        previous = Some(*day);
    }

    let last = *active_days.last().expect("no está vacío");
    let current = if last == today || last == today - 1 {
        let mut streak = 0u32;
        let mut day = last;
        while active_days.contains(&day) {
            streak += 1;
            day -= 1;
        }
        streak
    } else {
        0
    };
    (current, longest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::domain::{PointsTransaction, PomodoroSession, ScheduledTask, Task, TransactionType};
    use crate::repository::points::PointsRepository;
    use crate::repository::pomodoro::PomodoroRepository;
    use crate::repository::scheduled_task::ScheduledTaskRepository;
    use crate::repository::task::TaskRepository;

    const DAY: i64 = 86_400_000;
    const HOUR: i64 = 3_600_000;

    fn seeded() -> Database {
        let db = Database::open_in_memory().expect("db");
        db.with_tx(|tx| {
            let task_id = TaskRepository::insert(tx, &Task::new("Estudiar", 0))?;
            for (index, (completed, skipped, points)) in
                [(true, false, 20), (false, true, 0), (false, false, 0)]
                    .into_iter()
                    .enumerate()
            {
                let scheduled_id = ScheduledTaskRepository::insert(
                    tx,
                    &ScheduledTask {
                        id: None,
                        task_id,
                        scheduled_date: DAY,
                        start_hour: 9 + index as u8,
                        start_minute: 0,
                        end_hour: 10 + index as u8,
                        end_minute: 0,
                        is_completed: completed,
                        is_skipped: skipped,
                        actual_start_ms: None,
                        actual_end_ms: None,
                        points_earned: points,
                        created_at: 0,
                    },
                )?;
                if index == 0 {
                    PomodoroRepository::insert(
                        tx,
                        &PomodoroSession {
                            id: None,
                            scheduled_task_id: scheduled_id,
                            work_minutes_configured: 25,
                            break_minutes_configured: 5,
                            actual_work_ms: 25 * 60_000,
                            actual_break_ms: 0,
                            completed_pomodoros: 1,
                            is_completed: true,
                            started_at: DAY + 9 * HOUR,
                            ended_at: Some(DAY + 10 * HOUR),
                        },
                    )?;
                }
            }
            PointsRepository::insert(
                tx,
                &PointsTransaction::new(20, TransactionType::Earned, "Tarea completada", DAY),
            )?;
            Ok(())
        })
        .expect("seed");
        db
    }

    #[test]
    fn empty_period_reports_zeroes() {
        let db = Database::open_in_memory().expect("db");
        let report = db
            .with_conn(|conn| analyze(conn, 0, DAY, -180, DAY))
            .expect("analyze");
        assert_eq!(report.scheduled_total, 0);
        assert_eq!(report.completion_rate, 0.0);
        assert_eq!(report.current_streak, 0);
        assert!(!report.recommendations.is_empty());
    }

    #[test]
    fn aggregates_tasks_sessions_points_and_streak() {
        let db = seeded();
        let report = db
            .with_conn(|conn| analyze(conn, 0, DAY * 2, 0, DAY))
            .expect("analyze");

        assert_eq!(report.scheduled_total, 3);
        assert_eq!(report.scheduled_completed, 1);
        assert_eq!(report.scheduled_skipped, 1);
        assert!((report.completion_rate - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(report.pomodoros_completed, 1);
        assert_eq!(report.work_minutes, 25);
        assert_eq!(report.points_earned, 20);
        assert_eq!(report.active_days, 1);
        assert_eq!(report.current_streak, 1);
        assert_eq!(report.best_hour, Some(9));
        assert_eq!(
            report.sessions_by_hour,
            vec![HourBucket {
                hour: 9,
                work_ms: 25 * 60_000
            }]
        );
        assert!(
            report
                .recommendations
                .iter()
                .any(|tip| tip.contains("hora más productiva"))
        );
    }

    #[test]
    fn streak_breaks_when_gap_is_large() {
        let days: BTreeSet<i64> = [1, 2, 3, 10].into_iter().collect();
        assert_eq!(streaks(&days, 10), (1, 3));
        assert_eq!(streaks(&days, 12), (0, 3));
        assert_eq!(streaks(&BTreeSet::new(), 0), (0, 0));
    }
}
