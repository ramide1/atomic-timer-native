//! API entre Kotlin y Rust.
//!
//! Cada llamada recibe un nombre de método y argumentos JSON, y devuelve
//! `{"ok":true,"data":...}` o `{"ok":false,"error":"..."}`.
//!
//! El dispatcher es independiente de Android para poder testearlo en desktop.

use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use atomictimer_core::db::Database;
use atomictimer_core::domain::{
    PointsTransaction, PomodoroSession, Reward, RewardCategory, ScheduledTask, Task,
    TransactionType,
};
use atomictimer_core::points::PointsEngine;
use atomictimer_core::repository::points::PointsRepository;
use atomictimer_core::repository::pomodoro::PomodoroRepository;
use atomictimer_core::repository::reward::RewardRepository;
use atomictimer_core::repository::scheduled_task::ScheduledTaskRepository;
use atomictimer_core::repository::settings::SettingsRepository;
use atomictimer_core::repository::stats::daily_stats;
use atomictimer_core::repository::task::TaskRepository;
use atomictimer_core::timer::{
    Clock, SystemClock, TimerEvent, TimerService, TimerSnapshot, TimerUpdate,
};
use atomictimer_core::{CoreError, CoreResult};

/// Estado del core compartido por todas las llamadas de la app.
pub struct Core {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
    timer: Mutex<Option<TimerService>>,
}

impl Core {
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        Ok(Self {
            db: Arc::new(Database::open(path)?),
            clock: Arc::new(SystemClock),
            timer: Mutex::new(None),
        })
    }

    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            db: Arc::new(Database::open_in_memory().expect("base en memoria")),
            clock: Arc::new(SystemClock),
            timer: Mutex::new(None),
        }
    }

    /// Usa otro reloj (tests).
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    #[must_use]
    pub fn database(&self) -> &Database {
        &self.db
    }

    /// Ejecuta una llamada y devuelve siempre un sobre JSON válido.
    pub fn dispatch(&self, method: &str, args: &str) -> String {
        let args: Value = if args.trim().is_empty() {
            json!({})
        } else {
            match serde_json::from_str(args) {
                Ok(value) => value,
                Err(error) => {
                    return json!({"ok": false, "error": format!("argumentos inválidos: {error}")})
                        .to_string();
                }
            }
        };
        match self.route(method, &args) {
            Ok(data) => json!({"ok": true, "data": data}).to_string(),
            Err(error) => json!({"ok": false, "error": error.to_string()}).to_string(),
        }
    }

    fn route(&self, method: &str, args: &Value) -> CoreResult<Value> {
        match method {
            // ── Tareas ──────────────────────────────────────────
            "tasks.list_active" => self
                .db
                .with_conn(|c| to_value(TaskRepository::list_active(c)?)),
            "tasks.list_all" => self
                .db
                .with_conn(|c| to_value(TaskRepository::list_all(c)?)),
            "tasks.list_by_category" => {
                let category = arg_str(args, "category")?;
                self.db
                    .with_conn(|c| to_value(TaskRepository::list_by_category(c, &category)?))
            }
            "tasks.get" => {
                let id = arg_i64(args, "id")?;
                self.db.with_conn(|c| to_value(TaskRepository::get(c, id)?))
            }
            "tasks.insert" => {
                let task: Task = arg(args, "task")?;
                self.db
                    .with_conn(|c| to_value(TaskRepository::insert(c, &task)?))
            }
            "tasks.update" => {
                let task: Task = arg(args, "task")?;
                self.db
                    .with_conn(|c| to_value(TaskRepository::update(c, &task)?))
            }
            "tasks.delete" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(TaskRepository::delete(c, id)?))
            }
            "tasks.deactivate" => {
                let id = arg_i64(args, "id")?;
                let now = self.now(args);
                self.db
                    .with_conn(|c| to_value(TaskRepository::deactivate(c, id, now)?))
            }
            "tasks.active_count" => self
                .db
                .with_conn(|c| to_value(TaskRepository::active_count(c)?)),

            // ── Tareas programadas ─────────────────────────────
            "scheduled.list_by_date" => {
                let date = arg_i64(args, "date")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::list_by_date(c, date)?))
            }
            "scheduled.list_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::list_between(c, start, end)?))
            }
            "scheduled.list_by_task" => {
                let task_id = arg_i64(args, "task_id")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::list_by_task(c, task_id)?))
            }
            "scheduled.get" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::get(c, id)?))
            }
            "scheduled.get_at_time" => {
                let date = arg_i64(args, "date")?;
                let hour = arg_u32(args, "hour")? as u8;
                let minute = arg_u32(args, "minute")? as u8;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::get_at_time(c, date, hour, minute)?)
                })
            }
            "scheduled.pomodoro_config" => {
                let id = arg_i64(args, "id")?;
                self.db.with_conn(|c| {
                    Ok(ScheduledTaskRepository::pomodoro_config(c, id)?
                        .map_or(Value::Null, |(work, rest)| json!([work, rest])))
                })
            }
            "scheduled.insert" => {
                let scheduled: ScheduledTask = arg(args, "scheduled")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::insert(c, &scheduled)?))
            }
            "scheduled.update" => {
                let scheduled: ScheduledTask = arg(args, "scheduled")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::update(c, &scheduled)?))
            }
            "scheduled.delete" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::delete(c, id)?))
            }
            "scheduled.complete" => {
                let id = arg_i64(args, "id")?;
                let start = arg_i64(args, "actual_start_ms")?;
                let end = arg_i64(args, "actual_end_ms")?;
                let points = arg_i32(args, "points_earned")?;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::complete(
                        c, id, start, end, points,
                    )?)
                })
            }
            "scheduled.skip" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(ScheduledTaskRepository::skip(c, id)?))
            }
            "scheduled.completed_count_for_date" => {
                let date = arg_i64(args, "date")?;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::completed_count_for_date(c, date)?)
                })
            }
            "scheduled.total_count_for_date" => {
                let date = arg_i64(args, "date")?;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::total_count_for_date(c, date)?)
                })
            }
            "scheduled.total_points_for_date" => {
                let date = arg_i64(args, "date")?;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::total_points_for_date(c, date)?)
                })
            }
            "scheduled.total_points_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db.with_conn(|c| {
                    to_value(ScheduledTaskRepository::total_points_between(
                        c, start, end,
                    )?)
                })
            }

            // ── Sesiones de pomodoro ────────────────────────────
            "pomodoro.list_by_scheduled" => {
                let id = arg_i64(args, "scheduled_task_id")?;
                self.db
                    .with_conn(|c| to_value(PomodoroRepository::list_by_scheduled_task(c, id)?))
            }
            "pomodoro.get" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(PomodoroRepository::get(c, id)?))
            }
            "pomodoro.insert" => {
                let session: PomodoroSession = arg(args, "session")?;
                self.db
                    .with_conn(|c| to_value(PomodoroRepository::insert(c, &session)?))
            }
            "pomodoro.update_progress" => {
                let id = arg_i64(args, "id")?;
                let work_ms = arg_i64(args, "actual_work_ms")?;
                let break_ms = arg_i64(args, "actual_break_ms")?;
                let completed = arg_u32(args, "completed_pomodoros")?;
                self.db.with_conn(|c| {
                    to_value(PomodoroRepository::update_progress(
                        c, id, work_ms, break_ms, completed,
                    )?)
                })
            }
            "pomodoro.complete" => {
                let id = arg_i64(args, "id")?;
                let ended_at = arg_i64(args, "ended_at")?;
                self.db
                    .with_conn(|c| to_value(PomodoroRepository::complete(c, id, ended_at)?))
            }
            "pomodoro.total_work_ms_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db.with_conn(|c| {
                    to_value(PomodoroRepository::total_work_ms_between(c, start, end)?)
                })
            }
            "pomodoro.total_pomodoros_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db.with_conn(|c| {
                    to_value(PomodoroRepository::total_pomodoros_between(c, start, end)?)
                })
            }

            // ── Puntos ─────────────────────────────────────────
            "points.list_all" => self
                .db
                .with_conn(|c| to_value(PointsRepository::list_all(c)?)),
            "points.list_by_type" => {
                let raw = arg_str(args, "type")?;
                let kind = TransactionType::parse(&raw).ok_or_else(|| {
                    CoreError::InvalidState(format!("tipo de transacción desconocido: {raw}"))
                })?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::list_by_type(c, kind)?))
            }
            "points.list_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::list_between(c, start, end)?))
            }
            "points.insert" => {
                let transaction: PointsTransaction = arg(args, "transaction")?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::insert(c, &transaction)?))
            }
            "points.total" => self.db.with_conn(|c| to_value(PointsRepository::total(c)?)),
            "points.total_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::total_between(c, start, end)?))
            }
            "points.earned_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::earned_between(c, start, end)?))
            }
            "points.spent_between" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                self.db
                    .with_conn(|c| to_value(PointsRepository::spent_between(c, start, end)?))
            }
            "points.purchase_reward" => {
                let reward_id = arg_i64(args, "reward_id")?;
                let now = self.now(args);
                let purchase = PointsEngine::purchase_reward(&self.db, reward_id, now)?;
                to_value(purchase)
            }

            // ── Recompensas ────────────────────────────────────
            "rewards.list_all" => self
                .db
                .with_conn(|c| to_value(RewardRepository::list_all(c)?)),
            "rewards.list_by_category" => {
                let raw = arg_str(args, "category")?;
                let category = RewardCategory::parse(&raw).ok_or_else(|| {
                    CoreError::InvalidState(format!("categoría desconocida: {raw}"))
                })?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::list_by_category(c, category)?))
            }
            "rewards.list_unlocked" => self
                .db
                .with_conn(|c| to_value(RewardRepository::list_unlocked(c)?)),
            "rewards.get" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::get(c, id)?))
            }
            "rewards.insert" => {
                let reward: Reward = arg(args, "reward")?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::insert(c, &reward)?))
            }
            "rewards.update" => {
                let reward: Reward = arg(args, "reward")?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::update(c, &reward)?))
            }
            "rewards.delete" => {
                let id = arg_i64(args, "id")?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::delete(c, id)?))
            }
            "rewards.unlock" => {
                let id = arg_i64(args, "id")?;
                let purchased_at = arg_i64(args, "purchased_at")?;
                self.db
                    .with_conn(|c| to_value(RewardRepository::unlock(c, id, purchased_at)?))
            }

            // ── Ajustes ────────────────────────────────────────
            "settings.get" => {
                let key = arg_str(args, "key")?;
                self.db
                    .with_conn(|c| to_value(SettingsRepository::get(c, &key)?))
            }
            "settings.set" => {
                let key = arg_str(args, "key")?;
                let value = arg_str(args, "value")?;
                self.db
                    .with_conn(|c| to_value(SettingsRepository::set(c, &key, &value)?))
            }
            "settings.get_int" => {
                let key = arg_str(args, "key")?;
                self.db
                    .with_conn(|c| to_value(SettingsRepository::get_int(c, &key)?))
            }
            "settings.set_int" => {
                let key = arg_str(args, "key")?;
                let value = arg_i64(args, "value")?;
                self.db
                    .with_conn(|c| to_value(SettingsRepository::set_int(c, &key, value)?))
            }

            // ── Estadísticas ───────────────────────────────────
            "stats.daily" => {
                let date = arg_i64(args, "date")?;
                let day_start = arg_i64(args, "day_start")?;
                let day_end = arg_i64(args, "day_end")?;
                self.db
                    .with_conn(|c| to_value(daily_stats(c, date, day_start, day_end)?))
            }
            "analysis.local" => {
                let start = arg_i64(args, "start")?;
                let end = arg_i64(args, "end")?;
                let offset = arg_i32(args, "utc_offset_minutes")?;
                let now = self.now(args);
                self.db.with_conn(|c| {
                    to_value(atomictimer_core::analytics::analyze(
                        c, start, end, offset, now,
                    )?)
                })
            }

            // ── Timer ──────────────────────────────────────────
            "timer.start_for_scheduled" => {
                let id = arg_i64(args, "scheduled_task_id")?;
                let service = TimerService::start_for_scheduled_task(
                    self.db.clone(),
                    self.clock.clone(),
                    id,
                )?;
                let snapshot = service.snapshot();
                *self
                    .timer
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(service);
                to_value(snapshot_json(&snapshot))
            }
            "timer.start" => {
                let id = arg_i64(args, "scheduled_task_id")?;
                let work = arg_u32(args, "work_minutes")?;
                let rest = arg_u32(args, "break_minutes")?;
                let service =
                    TimerService::start(self.db.clone(), self.clock.clone(), id, work, rest)?;
                let snapshot = service.snapshot();
                *self
                    .timer
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(service);
                to_value(snapshot_json(&snapshot))
            }
            "timer.restore" => match TimerService::restore(self.db.clone(), self.clock.clone())? {
                Some((service, update)) => {
                    *self
                        .timer
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(service);
                    to_value(update_json(&update))
                }
                None => Ok(Value::Null),
            },
            "timer.tick" => to_value(update_json(&self.timer_op(TimerService::tick)?)),
            "timer.start_countdown" => to_value(update_json(
                &self.timer_op(|timer| timer.start_countdown())?,
            )),
            "timer.pause" => to_value(update_json(&self.timer_op(TimerService::pause)?)),
            "timer.resume" => to_value(update_json(&self.timer_op(|timer| timer.resume())?)),
            "timer.start_break" => {
                to_value(update_json(&self.timer_op(|timer| timer.start_break())?))
            }
            "timer.skip_break" => {
                to_value(update_json(&self.timer_op(|timer| timer.skip_break())?))
            }
            "timer.reset" => to_value(update_json(&self.timer_op(TimerService::reset)?)),
            "timer.finish" => {
                let finished = {
                    let mut timer = self
                        .timer
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    match timer.as_mut() {
                        Some(service) => service.finish()?,
                        None => None,
                    }
                };
                *self
                    .timer
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
                to_value(finished)
            }
            "timer.set_work_minutes" => {
                let minutes = arg_u32(args, "minutes")?;
                let changed = {
                    let mut timer = self
                        .timer
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    match timer.as_mut() {
                        Some(service) => service.set_work_minutes(minutes)?,
                        None => false,
                    }
                };
                to_value(changed)
            }
            "timer.set_break_minutes" => {
                let minutes = arg_u32(args, "minutes")?;
                let changed = {
                    let mut timer = self
                        .timer
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    match timer.as_mut() {
                        Some(service) => service.set_break_minutes(minutes)?,
                        None => false,
                    }
                };
                to_value(changed)
            }
            "timer.snapshot" => match self
                .timer
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .as_ref()
            {
                Some(service) => to_value(snapshot_json(&service.snapshot())),
                None => Ok(Value::Null),
            },
            "timer.scheduled_task_id" => match self
                .timer
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .as_ref()
            {
                Some(service) => to_value(service.scheduled_task_id()),
                None => Ok(Value::Null),
            },

            other => Err(CoreError::InvalidState(format!(
                "método desconocido: {other}"
            ))),
        }
    }

    fn now(&self, args: &Value) -> i64 {
        args.get("now")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| self.clock.now_millis())
    }

    fn timer_op(
        &self,
        op: impl FnOnce(&mut TimerService) -> CoreResult<TimerUpdate>,
    ) -> CoreResult<TimerUpdate> {
        let mut timer = self
            .timer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let service = timer
            .as_mut()
            .ok_or_else(|| CoreError::InvalidState("no hay una sesión de timer activa".into()))?;
        op(service)
    }
}

// ─────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────

fn to_value<T: Serialize>(value: T) -> CoreResult<Value> {
    serde_json::to_value(value).map_err(|error| CoreError::InvalidState(error.to_string()))
}

fn arg<T: DeserializeOwned>(args: &Value, key: &str) -> CoreResult<T> {
    serde_json::from_value(args.get(key).cloned().unwrap_or(Value::Null))
        .map_err(|error| CoreError::InvalidState(format!("argumento «{key}» inválido: {error}")))
}

fn arg_i64(args: &Value, key: &str) -> CoreResult<i64> {
    args.get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| CoreError::InvalidState(format!("falta el argumento «{key}»")))
}

fn arg_i32(args: &Value, key: &str) -> CoreResult<i32> {
    Ok(arg_i64(args, key)? as i32)
}

fn arg_u32(args: &Value, key: &str) -> CoreResult<u32> {
    Ok(arg_i64(args, key)? as u32)
}

fn arg_str(args: &Value, key: &str) -> CoreResult<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| CoreError::InvalidState(format!("falta el argumento «{key}»")))
}

fn snapshot_json(snapshot: &TimerSnapshot) -> Value {
    let progress = if snapshot.total_ms > 0 {
        1.0 - (snapshot.remaining_ms as f64 / snapshot.total_ms as f64)
    } else {
        0.0
    };
    json!({
        "phase": snapshot.phase.as_str(),
        "state": snapshot.state.as_str(),
        "work_minutes": snapshot.work_minutes,
        "break_minutes": snapshot.break_minutes,
        "remaining_ms": snapshot.remaining_ms,
        "total_ms": snapshot.total_ms,
        "completed_pomodoros": snapshot.completed_pomodoros,
        "total_work_ms": snapshot.total_work_ms,
        "total_break_ms": snapshot.total_break_ms,
        "progress": progress.clamp(0.0, 1.0),
    })
}

fn update_json(update: &TimerUpdate) -> Value {
    json!({
        "points_awarded": update.points_awarded,
        "events": update.events.iter().map(event_json).collect::<Vec<_>>(),
        "snapshot": snapshot_json(&update.snapshot),
    })
}

fn event_json(event: &TimerEvent) -> Value {
    match event {
        TimerEvent::Tick { remaining_ms } => json!({"type": "tick", "remaining_ms": remaining_ms}),
        TimerEvent::WorkCompleted {
            completed_pomodoros,
            work_ms,
        } => json!({
            "type": "work_completed",
            "completed_pomodoros": completed_pomodoros,
            "work_ms": work_ms,
        }),
        TimerEvent::BreakCompleted => json!({"type": "break_completed"}),
        TimerEvent::BreakSkipped => json!({"type": "break_skipped"}),
    }
}
