//! UI de Atomic Timer en Slint, compartida entre desktop y Android.
//!
//! Las pantallas viven en `ui/*.slint`; este crate las expone como componentes
//! y conecta callbacks con `atomictimer-core`.

slint::include_modules!();

mod dates;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use atomictimer_core::db::Database;
use atomictimer_core::domain::{PointsTransaction, Reward, ScheduledTask, Task, TransactionType};
use atomictimer_core::points::PointsEngine;
use atomictimer_core::repository::points::PointsRepository;
use atomictimer_core::repository::reward::RewardRepository;
use atomictimer_core::repository::scheduled_task::ScheduledTaskRepository;
use atomictimer_core::repository::settings::SettingsRepository;
use atomictimer_core::repository::task::TaskRepository;
use atomictimer_core::timer::{Clock, SystemClock, TimerService, TimerSnapshot, TimerState};
use atomictimer_core::{CoreError, CoreResult};
use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use slint::{ModelRc, Timer as SlintTimer, TimerMode, VecModel};

use dates::{date_label, month_label, start_of_day};

const THEME_KEY: &str = "theme";
const ACCENT_KEY: &str = "accent";

// ─────────────────────────────────────────────────────────────
// Entrada
// ─────────────────────────────────────────────────────────────

/// Abre la base en `db_path` y corre la ventana de escritorio.
pub fn run(db_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let db = Arc::new(Database::open(db_path)?);
    let ui = build_ui(db);
    ui.run()?;
    Ok(())
}

/// Construye la ventana con todos los callbacks conectados al core.
///
/// Los callbacks guardan el estado de la app, así que la ventana mantiene viva
/// toda la aplicación. Expuesto para tests de integración de UI.
#[must_use]
pub fn build_ui(db: Arc<Database>) -> AppWindow {
    let ui = AppWindow::new().expect("no se pudo crear la ventana Slint");
    let state = Rc::new(AppState::new(db));
    state.seed_if_empty();
    state.apply_settings(&ui);
    wire(&ui, &state);
    state.restore_timer(&ui);
    state.refresh_all(&ui);
    ui
}

// ─────────────────────────────────────────────────────────────
// Estado
// ─────────────────────────────────────────────────────────────

struct AppState {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
    ticker: SlintTimer,
    timer: RefCell<Option<TimerService>>,
    timer_task_name: RefCell<String>,
    selected_date: Cell<i64>,
    view_year: Cell<i32>,
    view_month: Cell<u32>,
    editing_task: Cell<Option<i64>>,
    selected_schedule_task: Cell<i64>,
}

impl AppState {
    fn new(db: Arc<Database>) -> Self {
        let today = start_of_day(Local::now().timestamp_millis());
        let today_dt = Local
            .timestamp_millis_opt(today)
            .single()
            .unwrap_or_else(Local::now);
        Self {
            db,
            clock: Arc::new(SystemClock),
            ticker: SlintTimer::default(),
            timer: RefCell::new(None),
            timer_task_name: RefCell::new(String::new()),
            selected_date: Cell::new(today),
            view_year: Cell::new(today_dt.year()),
            view_month: Cell::new(today_dt.month()),
            editing_task: Cell::new(None),
            selected_schedule_task: Cell::new(0),
        }
    }

    /// Datos iniciales mínimos para que la app no arranque sin recompensas.
    fn seed_if_empty(&self) {
        let empty = self
            .db
            .with_conn(|conn| Ok(RewardRepository::list_all(conn)?.is_empty()))
            .unwrap_or(false);
        if !empty {
            return;
        }
        let now = self.clock.now_millis();
        let defaults = [
            (
                "Una hora de series",
                "Ver un capítulo tranquilo",
                "TIME",
                60,
                "📺",
            ),
            (
                "Pedir comida rica",
                "Un pedido sin culpa",
                "TIME",
                120,
                "🍕",
            ),
            (
                "Tema nuevo",
                "Cambiar el acento de la app",
                "AESTHETIC",
                80,
                "🎨",
            ),
            (
                "Día libre mental",
                "Un día sin tareas",
                "ACHIEVEMENT",
                300,
                "🧘",
            ),
        ];
        let _ = self.db.with_tx(|tx| {
            for (name, description, category, cost, emoji) in defaults {
                RewardRepository::insert(
                    tx,
                    &Reward {
                        id: None,
                        name: name.into(),
                        description: description.into(),
                        category: atomictimer_core::domain::RewardCategory::parse(category)
                            .expect("categoría válida"),
                        cost_points: cost,
                        icon_emoji: emoji.into(),
                        is_unlocked: false,
                        purchased_at: None,
                        created_at: now,
                    },
                )?;
            }
            Ok(())
        });
    }

    fn apply_settings(&self, ui: &AppWindow) {
        let (theme_value, accent) = self
            .db
            .with_conn(|conn| {
                Ok((
                    SettingsRepository::get_int(conn, THEME_KEY)?.unwrap_or(0),
                    SettingsRepository::get_int(conn, ACCENT_KEY)?.unwrap_or(0),
                ))
            })
            .unwrap_or((0, 0));
        ui.global::<Theme>().set_dark_mode(theme_value == 1);
        ui.global::<Theme>().set_accent_index(accent as i32);
    }

    fn save_theme(&self, ui: &AppWindow, mode: i32) {
        let _ = self
            .db
            .with_conn(|conn| SettingsRepository::set_int(conn, THEME_KEY, i64::from(mode)));
        ui.global::<Theme>().set_dark_mode(mode == 1);
    }

    fn save_accent(&self, ui: &AppWindow, index: i32) {
        let _ = self
            .db
            .with_conn(|conn| SettingsRepository::set_int(conn, ACCENT_KEY, i64::from(index)));
        ui.global::<Theme>().set_accent_index(index);
    }

    // ─────────────────────────────────────────────────────────
    // Refresco de modelos
    // ─────────────────────────────────────────────────────────

    fn refresh_all(&self, ui: &AppWindow) {
        self.refresh_tasks(ui);
        self.refresh_calendar(ui);
        self.refresh_points(ui);
        self.refresh_timer(ui);
    }

    fn tasks(&self) -> Vec<Task> {
        self.db
            .with_conn(TaskRepository::list_active)
            .unwrap_or_default()
    }

    fn task_map(&self) -> HashMap<i64, Task> {
        self.db
            .with_conn(TaskRepository::list_all)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|task| task.id.map(|id| (id, task)))
            .collect()
    }

    fn refresh_tasks(&self, ui: &AppWindow) {
        let items: Vec<TaskItem> = self.tasks().iter().map(task_item).collect();
        ui.set_tasks(ModelRc::new(VecModel::from(items)));
    }

    fn refresh_calendar(&self, ui: &AppWindow) {
        self.refresh_calendar_grid(ui);

        let selected = self.selected_date.get();
        ui.set_month_label(month_label(self.view_year.get(), self.view_month.get()).into());
        ui.set_date_label(date_label(selected).into());

        let task_map = self.task_map();
        let scheduled = self
            .db
            .with_conn(|conn| ScheduledTaskRepository::list_by_date(conn, selected))
            .unwrap_or_default();
        let items: Vec<ScheduledItem> = scheduled
            .iter()
            .map(|item| scheduled_item(item, task_map.get(&item.task_id)))
            .collect();
        ui.set_scheduled_tasks(ModelRc::new(VecModel::from(items)));
    }

    fn refresh_calendar_grid(&self, ui: &AppWindow) {
        let year = self.view_year.get();
        let month = self.view_month.get();
        let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
            return;
        };
        let offset = i64::from(first.weekday().num_days_from_monday());
        let grid_start = first - Duration::days(offset);
        let grid_end = grid_start + Duration::days(41);

        let range_start = dates::local_day_start(grid_start);
        let range_end = dates::local_day_start(grid_end + Duration::days(1));
        let busy: HashSet<i64> = self
            .db
            .with_conn(|conn| {
                let list = ScheduledTaskRepository::list_between(conn, range_start, range_end)?;
                Ok(list.into_iter().map(|item| item.scheduled_date).collect())
            })
            .unwrap_or_default();

        let selected = self.selected_date.get();
        let today = start_of_day(Local::now().timestamp_millis());
        let days: Vec<DayCell> = (0..42)
            .map(|index| {
                let date = grid_start + Duration::days(index);
                let day_start = dates::local_day_start(date);
                DayCell {
                    day: date.day() as i32,
                    epoch_day: dates::epoch_day(date),
                    in_month: date.month() == month && date.year() == year,
                    is_today: day_start == today,
                    is_selected: day_start == selected,
                    has_tasks: busy.contains(&day_start),
                }
            })
            .collect();
        ui.set_calendar_days(ModelRc::new(VecModel::from(days)));
    }

    fn refresh_points(&self, ui: &AppWindow) {
        let (balance, transactions) = self
            .db
            .with_conn(|conn| {
                let balance = PointsEngine::balance(conn)?;
                let transactions = PointsRepository::list_all(conn)?;
                Ok((balance, transactions))
            })
            .unwrap_or((0, Vec::new()));
        let rewards = self
            .db
            .with_conn(RewardRepository::list_all)
            .unwrap_or_default();

        let earned: i32 = transactions
            .iter()
            .filter(|item| item.amount > 0)
            .map(|item| item.amount)
            .sum();
        let spent: i32 = transactions
            .iter()
            .filter(|item| item.amount < 0)
            .map(|item| -item.amount)
            .sum();

        ui.set_total_points(balance);
        ui.set_earned_points(earned);
        ui.set_spent_points(spent);
        ui.set_transactions(ModelRc::new(VecModel::from(
            transactions
                .iter()
                .take(10)
                .map(transaction_item)
                .collect::<Vec<_>>(),
        )));
        ui.set_rewards(ModelRc::new(VecModel::from(
            rewards.iter().map(reward_item).collect::<Vec<_>>(),
        )));
    }

    fn refresh_timer(&self, ui: &AppWindow) {
        let timer = self.timer.borrow();
        let Some(service) = timer.as_ref() else {
            ui.set_has_active_timer(false);
            ui.set_timer(default_timer_view());
            return;
        };
        let snapshot = service.snapshot();
        let points = self
            .db
            .with_conn(|conn| {
                PointsRepository::total_for_scheduled_task(conn, service.scheduled_task_id())
            })
            .unwrap_or(0);
        ui.set_has_active_timer(true);
        ui.set_timer(TimerView {
            task_name: self.timer_task_name.borrow().clone().into(),
            remaining_label: format_remaining(snapshot.remaining_ms).into(),
            progress: progress(&snapshot),
            state: snapshot.state.as_str().into(),
            phase: snapshot.phase.as_str().into(),
            completed_pomodoros: snapshot.completed_pomodoros as i32,
            points_earned: points as i32,
            work_minutes: snapshot.work_minutes as i32,
            break_minutes: snapshot.break_minutes as i32,
        });
    }

    // ─────────────────────────────────────────────────────────
    // Timer
    // ─────────────────────────────────────────────────────────

    fn start_timer(&self, ui: &AppWindow, scheduled_task_id: i64) {
        match TimerService::start_for_scheduled_task(
            self.db.clone(),
            self.clock.clone(),
            scheduled_task_id,
        ) {
            Ok(service) => {
                *self.timer_task_name.borrow_mut() = self.scheduled_task_name(scheduled_task_id);
                *self.timer.borrow_mut() = Some(service);
                ui.set_screen(4);
                self.refresh_timer(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn scheduled_task_name(&self, scheduled_task_id: i64) -> String {
        self.db
            .with_conn(|conn| {
                let Some(scheduled) = ScheduledTaskRepository::get(conn, scheduled_task_id)? else {
                    return Ok("Tarea".to_string());
                };
                Ok(TaskRepository::get(conn, scheduled.task_id)?
                    .map_or_else(|| "Tarea".to_string(), |task| task.name))
            })
            .unwrap_or_else(|_| "Tarea".to_string())
    }

    fn timer_op(
        &self,
        ui: &AppWindow,
        op: impl FnOnce(&mut TimerService) -> CoreResult<atomictimer_core::timer::TimerUpdate>,
    ) {
        let result = {
            let mut timer = self.timer.borrow_mut();
            match timer.as_mut() {
                Some(service) => op(service),
                None => return,
            }
        };
        match result {
            Ok(update) => {
                if update.points_awarded > 0 {
                    show_toast(
                        ui,
                        &format!("Pomodoro completado: +{} pts", update.points_awarded),
                    );
                    self.refresh_points(ui);
                }
                self.refresh_timer(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    /// Avanza el timer si hay una sesión activa (llamado cada segundo).
    fn tick_timer(&self, ui: &AppWindow) {
        if self.timer.borrow().is_none() {
            return;
        }
        self.timer_op(ui, TimerService::tick);
    }

    fn toggle_timer(&self, ui: &AppWindow) {
        self.timer_op(ui, |service| {
            let snapshot = service.snapshot();
            match snapshot.state {
                TimerState::Running => service.pause(),
                TimerState::Paused | TimerState::Idle => service.start_countdown(),
                TimerState::Completed => Ok(atomictimer_core::timer::TimerUpdate {
                    events: Vec::new(),
                    points_awarded: 0,
                    snapshot,
                }),
            }
        });
    }

    fn start_break(&self, ui: &AppWindow) {
        self.timer_op(ui, TimerService::start_break);
    }

    fn skip_break(&self, ui: &AppWindow) {
        self.timer_op(ui, TimerService::skip_break);
    }

    fn reset_timer(&self, ui: &AppWindow) {
        self.timer_op(ui, TimerService::reset);
    }

    fn finish_timer(&self, ui: &AppWindow) {
        let result = {
            let mut timer = self.timer.borrow_mut();
            match timer.as_mut() {
                Some(service) => service.finish(),
                None => return,
            }
        };
        match result {
            Ok(_) => {
                *self.timer.borrow_mut() = None;
                self.refresh_timer(ui);
                self.refresh_points(ui);
                self.refresh_calendar(ui);
                ui.set_screen(0);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn restore_timer(&self, ui: &AppWindow) {
        match TimerService::restore(self.db.clone(), self.clock.clone()) {
            Ok(Some((service, update))) => {
                *self.timer_task_name.borrow_mut() =
                    self.scheduled_task_name(service.scheduled_task_id());
                *self.timer.borrow_mut() = Some(service);
                if update.points_awarded > 0 {
                    show_toast(
                        ui,
                        &format!(
                            "Pomodoro completado mientras no estabas: +{} pts",
                            update.points_awarded
                        ),
                    );
                }
                self.refresh_points(ui);
                self.refresh_timer(ui);
            }
            Ok(None) => {}
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    // ─────────────────────────────────────────────────────────
    // Tareas
    // ─────────────────────────────────────────────────────────

    fn open_new_task(&self, ui: &AppWindow) {
        self.editing_task.set(None);
        ui.set_editing_task_id(0);
        ui.set_draft(default_task_draft());
        ui.set_screen(5);
    }

    fn open_edit_task(&self, ui: &AppWindow, id: i64) {
        match self.db.with_conn(|conn| TaskRepository::get(conn, id)) {
            Ok(Some(task)) => {
                self.editing_task.set(Some(id));
                ui.set_editing_task_id(id as i32);
                ui.set_draft(task_draft(&task));
                ui.set_screen(5);
            }
            Ok(None) => show_toast(ui, "La tarea no existe"),
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn save_task(&self, ui: &AppWindow, draft: TaskDraft) {
        let editing = self.editing_task.get();
        let now = self.clock.now_millis();
        let selected_date = self.selected_date.get();

        let result = self.db.with_tx(|tx| {
            let mut task = match editing {
                Some(id) => TaskRepository::get(tx, id)?
                    .ok_or(CoreError::NotFound { entity: "task", id })?,
                None => Task::new(draft.name.to_string(), now),
            };
            task.name = draft.name.to_string();
            task.description = draft.description.to_string();
            task.category = draft.category.to_string();
            task.emoji = draft.emoji.to_string();
            task.pomodoro_work_minutes = (draft.work_minutes.max(5) as u32).min(120);
            task.pomodoro_break_minutes = (draft.break_minutes.max(1) as u32).min(30);
            task.base_points = draft.base_points.max(1);
            task.difficulty = draft.difficulty.clamp(0, 4) as f32 + 1.0;
            task.updated_at = now;

            let task_id = match task.id {
                Some(id) => {
                    TaskRepository::update(tx, &task)?;
                    id
                }
                None => TaskRepository::insert(tx, &task)?,
            };

            if draft.schedule_enabled {
                let (start_hour, start_minute) =
                    parse_time(&draft.schedule_start).ok_or_else(|| {
                        CoreError::InvalidState("hora de inicio inválida (HH:MM)".into())
                    })?;
                let (end_hour, end_minute) = parse_time(&draft.schedule_end).ok_or_else(|| {
                    CoreError::InvalidState("hora de fin inválida (HH:MM)".into())
                })?;
                ScheduledTaskRepository::insert(
                    tx,
                    &ScheduledTask {
                        id: None,
                        task_id,
                        scheduled_date: selected_date,
                        start_hour,
                        start_minute,
                        end_hour,
                        end_minute,
                        is_completed: false,
                        is_skipped: false,
                        actual_start_ms: None,
                        actual_end_ms: None,
                        points_earned: 0,
                        created_at: now,
                    },
                )?;
            }
            Ok(())
        });

        match result {
            Ok(()) => {
                self.editing_task.set(None);
                ui.set_screen(1);
                self.refresh_tasks(ui);
                self.refresh_calendar(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn delete_task(&self, ui: &AppWindow, id: i64) {
        match self.db.with_conn(|conn| TaskRepository::delete(conn, id)) {
            Ok(_) => {
                if self.editing_task.get() == Some(id) {
                    self.editing_task.set(None);
                    ui.set_screen(1);
                }
                self.refresh_tasks(ui);
                self.refresh_calendar(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    // ─────────────────────────────────────────────────────────
    // Calendario
    // ─────────────────────────────────────────────────────────

    fn select_date(&self, ui: &AppWindow, epoch_day: i32) {
        self.selected_date
            .set(dates::local_day_start(dates::date_from_epoch_day(
                epoch_day,
            )));
        self.refresh_calendar(ui);
    }

    fn shift_month(&self, ui: &AppWindow, delta: i32) {
        let (mut year, mut month) = (self.view_year.get(), self.view_month.get() as i32 + delta);
        if month < 1 {
            month = 12;
            year -= 1;
        } else if month > 12 {
            month = 1;
            year += 1;
        }
        self.view_year.set(year);
        self.view_month.set(month as u32);
        self.refresh_calendar_grid(ui);
    }

    fn go_today(&self, ui: &AppWindow) {
        let today = start_of_day(Local::now().timestamp_millis());
        self.selected_date.set(today);
        let dt = Local
            .timestamp_millis_opt(today)
            .single()
            .unwrap_or_else(Local::now);
        self.view_year.set(dt.year());
        self.view_month.set(dt.month());
        self.refresh_calendar(ui);
    }

    fn open_schedule(&self, ui: &AppWindow) {
        let tasks = self.tasks();
        let first = tasks.first().and_then(|task| task.id).unwrap_or(0);
        self.selected_schedule_task.set(first);
        ui.set_available_tasks(ModelRc::new(VecModel::from(
            tasks.iter().map(task_item).collect::<Vec<_>>(),
        )));
        ui.set_selected_schedule_task(first as i32);
        ui.set_schedule_draft(ScheduleDraft {
            task_id: first as i32,
            start_time: "09:00".into(),
            end_time: "10:00".into(),
        });
        ui.set_show_schedule_dialog(true);
    }

    fn save_schedule(&self, ui: &AppWindow, draft: ScheduleDraft) {
        let Some((start_hour, start_minute)) = parse_time(&draft.start_time) else {
            show_toast(ui, "Hora de inicio inválida (HH:MM)");
            return;
        };
        let Some((end_hour, end_minute)) = parse_time(&draft.end_time) else {
            show_toast(ui, "Hora de fin inválida (HH:MM)");
            return;
        };
        let scheduled = ScheduledTask {
            id: None,
            task_id: i64::from(draft.task_id),
            scheduled_date: self.selected_date.get(),
            start_hour,
            start_minute,
            end_hour,
            end_minute,
            is_completed: false,
            is_skipped: false,
            actual_start_ms: None,
            actual_end_ms: None,
            points_earned: 0,
            created_at: self.clock.now_millis(),
        };
        match self
            .db
            .with_conn(|conn| ScheduledTaskRepository::insert(conn, &scheduled))
        {
            Ok(_) => {
                ui.set_show_schedule_dialog(false);
                self.refresh_calendar(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn complete_scheduled(&self, ui: &AppWindow, id: i64) {
        let now = self.clock.now_millis();
        let result = self.db.with_tx(|tx| {
            let scheduled = ScheduledTaskRepository::get(tx, id)?.ok_or(CoreError::NotFound {
                entity: "scheduled_task",
                id,
            })?;
            let points = (i64::from(scheduled.duration_minutes().max(0)) * 3 / 2) as i32;
            ScheduledTaskRepository::complete(
                tx,
                id,
                scheduled.actual_start_ms.unwrap_or(now),
                now,
                points,
            )?;
            if points > 0 {
                let name = TaskRepository::get(tx, scheduled.task_id)?
                    .map_or_else(|| "Tarea".to_string(), |task| task.name);
                let mut transaction = PointsTransaction::new(
                    points,
                    TransactionType::Earned,
                    format!("Tarea completada: {name}"),
                    now,
                );
                transaction.related_task_id = Some(scheduled.task_id);
                transaction.related_scheduled_task_id = Some(id);
                PointsRepository::insert(tx, &transaction)?;
            }
            Ok(points)
        });

        match result {
            Ok(points) => {
                show_toast(ui, &format!("Tarea completada: +{points} pts"));
                self.refresh_calendar(ui);
                self.refresh_points(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn skip_scheduled(&self, ui: &AppWindow, id: i64) {
        match self
            .db
            .with_conn(|conn| ScheduledTaskRepository::skip(conn, id))
        {
            Ok(()) => self.refresh_calendar(ui),
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn delete_scheduled(&self, ui: &AppWindow, id: i64) {
        let active = self
            .timer
            .borrow()
            .as_ref()
            .is_some_and(|service| service.scheduled_task_id() == id);
        if active {
            *self.timer.borrow_mut() = None;
            self.refresh_timer(ui);
        }
        match self
            .db
            .with_conn(|conn| ScheduledTaskRepository::delete(conn, id))
        {
            Ok(_) => self.refresh_calendar(ui),
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }

    fn purchase_reward(&self, ui: &AppWindow, id: i64) {
        match PointsEngine::purchase_reward(&self.db, id, self.clock.now_millis()) {
            Ok(purchase) => {
                show_toast(ui, &format!("Canjeaste «{}»", purchase.reward.name));
                self.refresh_points(ui);
            }
            Err(error) => show_toast(ui, &error.to_string()),
        }
    }
}

// ─────────────────────────────────────────────────────────────
// Conexión de callbacks
// ─────────────────────────────────────────────────────────────

fn wire(ui: &AppWindow, state: &Rc<AppState>) {
    // Ticker de un segundo para el timer
    {
        let weak_state = Rc::downgrade(state);
        let ui_weak = ui.as_weak();
        state.ticker.start(
            TimerMode::Repeated,
            std::time::Duration::from_secs(1),
            move || {
                if let Some(state) = weak_state.upgrade()
                    && let Some(ui) = ui_weak.upgrade()
                {
                    state.tick_timer(&ui);
                }
            },
        );
    }

    // Navegación
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_navigate(move |screen| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_screen(screen);
                match screen {
                    0 => state.refresh_calendar(&ui),
                    1 => state.refresh_tasks(&ui),
                    2 => state.refresh_points(&ui),
                    _ => {}
                }
            }
        });
    }

    // Tareas
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_add_task(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.open_new_task(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_edit_task(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.open_edit_task(&ui, i64::from(id));
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_delete_task(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.delete_task(&ui, i64::from(id));
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_save_task(move |draft| {
            if let Some(ui) = ui_weak.upgrade() {
                state.save_task(&ui, draft);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_cancel_task_form(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.editing_task.set(None);
                ui.set_screen(1);
            }
        });
    }

    // Calendario
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_select_date(move |date| {
            if let Some(ui) = ui_weak.upgrade() {
                state.select_date(&ui, date);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_prev_month(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.shift_month(&ui, -1);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_next_month(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.shift_month(&ui, 1);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_today(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.go_today(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_open_schedule(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.open_schedule(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_close_schedule(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_show_schedule_dialog(false);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_pick_task(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.selected_schedule_task.set(i64::from(id));
                ui.set_selected_schedule_task(id);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_save_schedule(move |draft| {
            if let Some(ui) = ui_weak.upgrade() {
                state.save_schedule(&ui, draft);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_start_scheduled(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.start_timer(&ui, i64::from(id));
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_complete_scheduled(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.complete_scheduled(&ui, i64::from(id));
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_skip_scheduled(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.skip_scheduled(&ui, i64::from(id));
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_delete_scheduled(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.delete_scheduled(&ui, i64::from(id));
            }
        });
    }

    // Timer
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_toggle_timer(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.toggle_timer(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_reset_timer(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.reset_timer(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_start_break(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.start_break(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_skip_break(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.skip_break(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_finish_timer(move || {
            if let Some(ui) = ui_weak.upgrade() {
                state.finish_timer(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_back_from_timer(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_screen(0);
            }
        });
    }

    // Puntos
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_purchase_reward(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                state.purchase_reward(&ui, i64::from(id));
            }
        });
    }

    // Ajustes
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_set_theme(move |mode| {
            if let Some(ui) = ui_weak.upgrade() {
                state.save_theme(&ui, mode);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(state);
        ui.on_set_accent(move |index| {
            if let Some(ui) = ui_weak.upgrade() {
                state.save_accent(&ui, index);
            }
        });
    }
}

// ─────────────────────────────────────────────────────────────
// Conversiones y helpers
// ─────────────────────────────────────────────────────────────

fn task_item(task: &Task) -> TaskItem {
    TaskItem {
        task_id: task.id.unwrap_or(0) as i32,
        name: task.name.clone().into(),
        description: task.description.clone().into(),
        category: task.category.clone().into(),
        emoji: task.emoji.clone().into(),
        task_color: parse_color(&task.color_hex),
        work_minutes: task.pomodoro_work_minutes as i32,
        break_minutes: task.pomodoro_break_minutes as i32,
        base_points: task.base_points,
        difficulty: ((task.difficulty - 1.0).round() as i32).clamp(0, 4),
    }
}

fn scheduled_item(scheduled: &ScheduledTask, task: Option<&Task>) -> ScheduledItem {
    ScheduledItem {
        item_id: scheduled.id.unwrap_or(0) as i32,
        task_id: scheduled.task_id as i32,
        task_name: task
            .map_or_else(|| "Tarea".to_string(), |task| task.name.clone())
            .into(),
        emoji: task
            .map(|task| task.emoji.clone())
            .unwrap_or_default()
            .into(),
        start_time: scheduled.start_time_string().into(),
        end_time: scheduled.end_time_string().into(),
        is_completed: scheduled.is_completed,
        is_skipped: scheduled.is_skipped,
        points: scheduled.points_earned,
        task_color: task.map_or_else(
            || parse_color(Task::DEFAULT_COLOR),
            |task| parse_color(&task.color_hex),
        ),
    }
}

fn transaction_item(transaction: &PointsTransaction) -> TransactionItem {
    TransactionItem {
        description: transaction.description.clone().into(),
        kind: match transaction.kind {
            TransactionType::Earned => "Ganado",
            TransactionType::Spent => "Gastado",
            TransactionType::Bonus => "Bonus",
            TransactionType::Penalty => "Penalidad",
        }
        .into(),
        amount: transaction.amount,
        amount_label: format!(
            "{}{}",
            if transaction.amount > 0 { "+" } else { "" },
            transaction.amount
        )
        .into(),
        is_positive: transaction.amount > 0,
    }
}

fn reward_item(reward: &Reward) -> RewardItem {
    RewardItem {
        reward_id: reward.id.unwrap_or(0) as i32,
        name: reward.name.clone().into(),
        description: reward.description.clone().into(),
        emoji: reward.icon_emoji.clone().into(),
        cost: reward.cost_points,
        unlocked: reward.is_unlocked,
    }
}

fn task_draft(task: &Task) -> TaskDraft {
    TaskDraft {
        name: task.name.clone().into(),
        description: task.description.clone().into(),
        category: task.category.clone().into(),
        emoji: task.emoji.clone().into(),
        work_minutes: task.pomodoro_work_minutes as i32,
        break_minutes: task.pomodoro_break_minutes as i32,
        base_points: task.base_points,
        difficulty: ((task.difficulty - 1.0).round() as i32).clamp(0, 4),
        schedule_enabled: false,
        schedule_start: "09:00".into(),
        schedule_end: "10:00".into(),
    }
}

fn default_task_draft() -> TaskDraft {
    TaskDraft {
        name: "".into(),
        description: "".into(),
        category: "".into(),
        emoji: "".into(),
        work_minutes: Task::DEFAULT_WORK_MINUTES as i32,
        break_minutes: Task::DEFAULT_BREAK_MINUTES as i32,
        base_points: Task::DEFAULT_BASE_POINTS,
        difficulty: 0,
        schedule_enabled: false,
        schedule_start: "09:00".into(),
        schedule_end: "10:00".into(),
    }
}

fn default_timer_view() -> TimerView {
    TimerView {
        task_name: "".into(),
        remaining_label: "00:00".into(),
        progress: 0.0,
        state: "idle".into(),
        phase: "work".into(),
        completed_pomodoros: 0,
        points_earned: 0,
        work_minutes: Task::DEFAULT_WORK_MINUTES as i32,
        break_minutes: Task::DEFAULT_BREAK_MINUTES as i32,
    }
}

fn parse_color(hex: &str) -> slint::Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        )
    {
        return slint::Color::from_rgb_u8(r, g, b);
    }
    slint::Color::from_rgb_u8(255, 109, 58)
}

fn parse_time(text: &str) -> Option<(u8, u8)> {
    let (hour, minute) = text.trim().split_once(':')?;
    let hour: u8 = hour.trim().parse().ok()?;
    let minute: u8 = minute.trim().parse().ok()?;
    (hour < 24 && minute < 60).then_some((hour, minute))
}

fn format_remaining(ms: i64) -> String {
    let seconds = ms.max(0) / 1000;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn progress(snapshot: &TimerSnapshot) -> f32 {
    if snapshot.total_ms > 0 {
        (1.0 - snapshot.remaining_ms as f32 / snapshot.total_ms as f32).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn show_toast(ui: &AppWindow, message: &str) {
    ui.set_toast(message.into());
    let ui_weak = ui.as_weak();
    SlintTimer::single_shot(std::time::Duration::from_secs(3), move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_toast("".into());
        }
    });
}
