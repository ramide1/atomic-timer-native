//! Orquestación: motor del timer + persistencia + puntos, siempre transaccional.

use rusqlite::Connection;
use std::sync::Arc;

use crate::db::Database;
use crate::domain::PomodoroSession;
use crate::error::{CoreError, CoreResult};
use crate::points::PointsEngine;
use crate::repository::active_timer::ActiveTimerRepository;
use crate::repository::pomodoro::PomodoroRepository;
use crate::repository::scheduled_task::ScheduledTaskRepository;
use crate::timer::clock::Clock;
use crate::timer::engine::{ActiveTimer, TimerEngine, TimerEvent, TimerSnapshot};

/// Resultado de una operación sobre el timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerUpdate {
    pub events: Vec<TimerEvent>,
    pub points_awarded: i32,
    pub snapshot: TimerSnapshot,
}

/// Servicio del pomodoro para una sesión concreta.
///
/// Cada operación persiste el estado y los puntos en una misma transacción, de
/// modo que un cierre abrupto de la app nunca duplica ni pierde recompensas.
pub struct TimerService {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
    scheduled_task_id: i64,
    started_at: i64,
    engine: TimerEngine,
}

impl TimerService {
    /// Arranca una sesión nueva para una tarea programada.
    ///
    /// Si había otra sesión activa, se archiva antes en el historial.
    pub fn start(
        db: Arc<Database>,
        clock: Arc<dyn Clock>,
        scheduled_task_id: i64,
        work_minutes: u32,
        break_minutes: u32,
    ) -> CoreResult<Self> {
        let now = clock.now_millis();
        let mut engine = TimerEngine::new(work_minutes, break_minutes);
        engine.start(now);

        let service = Self {
            db: Arc::clone(&db),
            clock,
            scheduled_task_id,
            started_at: now,
            engine,
        };

        db.with_tx(|tx| {
            if let Some(previous) = ActiveTimerRepository::load(tx)? {
                archive(tx, &previous, now)?;
            }
            ActiveTimerRepository::save(tx, &service.active_timer())
        })?;

        Ok(service)
    }

    /// Arranca usando la configuración de pomodoro de la tarea asociada.
    pub fn start_for_scheduled_task(
        db: Arc<Database>,
        clock: Arc<dyn Clock>,
        scheduled_task_id: i64,
    ) -> CoreResult<Self> {
        let (work, rest) = db.with_conn(|conn| {
            ScheduledTaskRepository::pomodoro_config(conn, scheduled_task_id)?.ok_or(
                CoreError::NotFound {
                    entity: "scheduled_task",
                    id: scheduled_task_id,
                },
            )
        })?;
        Self::start(db, clock, scheduled_task_id, work, rest)
    }

    /// Recupera la sesión activa tras reiniciar el proceso o el teléfono.
    ///
    /// Si el reloj avanzó mientras la app estaba cerrada, se aplica ese tiempo
    /// (y se acreditan los puntos si el bloque de trabajo terminó en el ínterin).
    pub fn restore(
        db: Arc<Database>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Option<(Self, TimerUpdate)>> {
        let Some(active) = db.with_conn(ActiveTimerRepository::load)? else {
            return Ok(None);
        };

        let mut service = Self {
            db,
            clock,
            scheduled_task_id: active.scheduled_task_id,
            started_at: active.started_at,
            engine: TimerEngine::from_snapshot(active.snapshot),
        };
        let update = service.commit(TimerEngine::tick)?;
        Ok(Some((service, update)))
    }

    pub fn tick(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(TimerEngine::tick)
    }

    /// Arranca el contador si está detenido o pausado.
    pub fn start_countdown(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(|engine, now| {
            engine.start(now);
            Vec::new()
        })
    }

    pub fn pause(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(TimerEngine::pause)
    }

    pub fn resume(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(|engine, now| {
            engine.resume(now);
            Vec::new()
        })
    }

    pub fn start_break(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(|engine, now| {
            engine.start_break(now);
            Vec::new()
        })
    }

    pub fn skip_break(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(|engine, _| {
            if engine.skip_break() {
                vec![TimerEvent::BreakSkipped]
            } else {
                Vec::new()
            }
        })
    }

    pub fn reset(&mut self) -> CoreResult<TimerUpdate> {
        self.commit(|engine, _| {
            engine.reset();
            Vec::new()
        })
    }

    /// Cambia los minutos de trabajo solo si el timer está detenido.
    pub fn set_work_minutes(&mut self, minutes: u32) -> CoreResult<bool> {
        if !self.engine.set_work_minutes(minutes) {
            return Ok(false);
        }
        self.persist()?;
        Ok(true)
    }

    /// Cambia los minutos de descanso solo si el timer está detenido o terminó.
    pub fn set_break_minutes(&mut self, minutes: u32) -> CoreResult<bool> {
        if !self.engine.set_break_minutes(minutes) {
            return Ok(false);
        }
        self.persist()?;
        Ok(true)
    }

    /// Cierra la sesión: archiva el historial y libera el timer activo.
    ///
    /// Devuelve el id de la sesión archivada, o `None` si no hubo trabajo.
    /// El servicio queda inservible después de esta llamada.
    pub fn finish(&mut self) -> CoreResult<Option<i64>> {
        let now = self.clock.now_millis();
        let timer = self.active_timer();
        self.db.with_tx(|tx| archive(tx, &timer, now))
    }

    #[must_use]
    pub fn snapshot(&self) -> TimerSnapshot {
        self.engine.snapshot()
    }

    #[must_use]
    pub fn scheduled_task_id(&self) -> i64 {
        self.scheduled_task_id
    }

    /// Aplica un cambio del motor y persiste estado + puntos en una transacción.
    fn commit(
        &mut self,
        mutate: impl FnOnce(&mut TimerEngine, i64) -> Vec<TimerEvent>,
    ) -> CoreResult<TimerUpdate> {
        let now = self.clock.now_millis();
        let db = Arc::clone(&self.db);
        let engine = &mut self.engine;
        let scheduled_task_id = self.scheduled_task_id;
        let started_at = self.started_at;

        let (events, points_awarded) = db.with_tx(|tx| {
            let events = mutate(engine, now);
            let mut points_awarded = 0;
            for event in &events {
                if matches!(event, TimerEvent::WorkCompleted { .. }) {
                    points_awarded += PointsEngine::award_pomodoro(
                        tx,
                        engine.work_minutes(),
                        Some(scheduled_task_id),
                        now,
                    )?;
                }
            }
            ActiveTimerRepository::save(
                tx,
                &ActiveTimer {
                    scheduled_task_id,
                    started_at,
                    snapshot: engine.snapshot(),
                },
            )?;
            Ok((events, points_awarded))
        })?;

        Ok(TimerUpdate {
            events,
            points_awarded,
            snapshot: self.engine.snapshot(),
        })
    }

    fn persist(&self) -> CoreResult<()> {
        let timer = self.active_timer();
        self.db
            .with_tx(|tx| ActiveTimerRepository::save(tx, &timer))
    }

    fn active_timer(&self) -> ActiveTimer {
        ActiveTimer {
            scheduled_task_id: self.scheduled_task_id,
            started_at: self.started_at,
            snapshot: self.engine.snapshot(),
        }
    }
}

/// Pasa el timer activo al historial de sesiones y libera la fila activa.
fn archive(conn: &Connection, timer: &ActiveTimer, now: i64) -> CoreResult<Option<i64>> {
    if timer.snapshot.total_work_ms == 0 && timer.snapshot.completed_pomodoros == 0 {
        ActiveTimerRepository::clear(conn)?;
        return Ok(None);
    }

    let session = PomodoroSession {
        id: None,
        scheduled_task_id: timer.scheduled_task_id,
        work_minutes_configured: timer.snapshot.work_minutes,
        break_minutes_configured: timer.snapshot.break_minutes,
        actual_work_ms: timer.snapshot.total_work_ms,
        actual_break_ms: timer.snapshot.total_break_ms,
        completed_pomodoros: timer.snapshot.completed_pomodoros,
        is_completed: true,
        started_at: timer.started_at,
        ended_at: Some(now),
    };
    let id = PomodoroRepository::insert(conn, &session)?;
    ActiveTimerRepository::clear(conn)?;
    Ok(Some(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ScheduledTask, Task};
    use crate::repository::task::TaskRepository;
    use crate::timer::clock::ManualClock;
    use crate::timer::engine::{Phase, TimerState};

    const MINUTE: i64 = 60_000;

    struct Fixture {
        db: Arc<Database>,
        clock: Arc<ManualClock>,
        scheduled_task_id: i64,
    }

    fn fixture() -> Fixture {
        let db = Database::open_in_memory().expect("db");
        let clock = ManualClock::new(1_000_000);
        let scheduled_task_id = db
            .with_tx(|tx| {
                let task = Task::new("Escribir informe", 0);
                let task_id = TaskRepository::insert(tx, &task)?;
                let scheduled = ScheduledTask {
                    id: None,
                    task_id,
                    scheduled_date: 0,
                    start_hour: 9,
                    start_minute: 0,
                    end_hour: 10,
                    end_minute: 0,
                    is_completed: false,
                    is_skipped: false,
                    actual_start_ms: None,
                    actual_end_ms: None,
                    points_earned: 0,
                    created_at: 0,
                };
                ScheduledTaskRepository::insert(tx, &scheduled)
            })
            .expect("seed");
        Fixture {
            db: Arc::new(db),
            clock: Arc::new(clock),
            scheduled_task_id,
        }
    }

    impl Fixture {
        fn start(&self) -> TimerService {
            TimerService::start_for_scheduled_task(
                self.db.clone(),
                self.clock.clone(),
                self.scheduled_task_id,
            )
            .expect("start")
        }

        fn balance(&self) -> i32 {
            self.db.with_conn(PointsEngine::balance).expect("balance")
        }

        fn archived_sessions(&self) -> i64 {
            self.db
                .with_conn(|conn| {
                    Ok(
                        conn.query_row("SELECT COUNT(*) FROM pomodoro_sessions", [], |row| {
                            row.get(0)
                        })?,
                    )
                })
                .expect("count")
        }
    }

    #[test]
    fn start_uses_task_configuration() {
        let f = fixture();
        let service = f.start();
        assert_eq!(service.snapshot().work_minutes, 25);
        assert_eq!(service.snapshot().break_minutes, 5);
        assert_eq!(service.snapshot().state, TimerState::Running);
    }

    #[test]
    fn start_fails_for_unknown_scheduled_task() {
        let f = fixture();
        let result = TimerService::start_for_scheduled_task(f.db.clone(), f.clock.clone(), 999);
        assert!(matches!(result, Err(CoreError::NotFound { .. })));
    }

    #[test]
    fn completing_work_awards_points_once() {
        let f = fixture();
        let mut service = f.start();
        f.clock.advance(25 * MINUTE);

        let update = service.tick().expect("tick");
        assert!(matches!(
            update.events.as_slice(),
            [TimerEvent::WorkCompleted {
                completed_pomodoros: 1,
                ..
            }]
        ));
        assert_eq!(update.points_awarded, 37);
        assert_eq!(f.balance(), 37);

        let update = service.tick().expect("tick again");
        assert!(update.events.is_empty());
        assert_eq!(update.points_awarded, 0);
        assert_eq!(f.balance(), 37);
    }

    #[test]
    fn restore_after_app_closed_catches_up_and_awards_once() {
        let f = fixture();
        {
            let _service = f.start();
        }

        f.clock.advance(26 * MINUTE);
        {
            let (mut service, update) = TimerService::restore(f.db.clone(), f.clock.clone())
                .expect("restore")
                .expect("active timer");
            assert!(matches!(
                update.events.as_slice(),
                [TimerEvent::WorkCompleted { .. }]
            ));
            assert_eq!(update.points_awarded, 37);
            assert_eq!(f.balance(), 37);
            service.tick().expect("tick");
        }

        let (_, update) = TimerService::restore(f.db.clone(), f.clock.clone())
            .expect("restore")
            .expect("active timer");
        assert!(update.events.is_empty());
        assert_eq!(f.balance(), 37);
    }

    #[test]
    fn restore_returns_none_without_active_timer() {
        let f = fixture();
        assert!(
            TimerService::restore(f.db.clone(), f.clock.clone())
                .expect("restore")
                .is_none()
        );
    }

    #[test]
    fn pause_and_resume_persist_progress() {
        let f = fixture();
        {
            let mut service = f.start();
            f.clock.advance(5 * MINUTE);

            let update = service.pause().expect("pause");
            assert_eq!(update.snapshot.state, TimerState::Paused);
            assert_eq!(update.snapshot.remaining_ms, 20 * MINUTE);
        }

        let (mut service, update) = TimerService::restore(f.db.clone(), f.clock.clone())
            .expect("restore")
            .expect("active");
        assert_eq!(update.snapshot.state, TimerState::Paused);

        service.resume().expect("resume");
        f.clock.advance(MINUTE);
        let update = service.tick().expect("tick");
        assert_eq!(update.snapshot.remaining_ms, 19 * MINUTE);
    }

    #[test]
    fn finish_archives_session_and_clears_active() {
        let f = fixture();
        let mut service = f.start();
        f.clock.advance(10 * MINUTE);
        service.tick().expect("tick");

        let archived = service.finish().expect("finish");
        assert!(archived.is_some());
        assert_eq!(f.archived_sessions(), 1);
        assert!(
            f.db.with_conn(ActiveTimerRepository::load)
                .expect("load")
                .is_none()
        );

        let (work_ms, ended): (i64, Option<i64>) =
            f.db.with_conn(|conn| {
                Ok(conn.query_row(
                    "SELECT actual_work_ms, ended_at FROM pomodoro_sessions",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?)
            })
            .expect("session");
        assert_eq!(work_ms, 10 * MINUTE);
        assert_eq!(ended, Some(f.clock.now_millis()));
    }

    #[test]
    fn finish_without_work_does_not_archive() {
        let f = fixture();
        let mut service = f.start();
        assert_eq!(service.finish().expect("finish"), None);
        assert_eq!(f.archived_sessions(), 0);
    }

    #[test]
    fn starting_a_new_timer_archives_the_previous_one() {
        let f = fixture();
        let mut first = f.start();
        f.clock.advance(MINUTE);
        first.tick().expect("tick");

        let _second = f.start();
        assert_eq!(f.archived_sessions(), 1);
    }

    #[test]
    fn break_cycle_through_service() {
        let f = fixture();
        let mut service = f.start();
        f.clock.advance(25 * MINUTE);
        service.tick().expect("work tick");

        service.start_break().expect("break");
        assert_eq!(service.snapshot().phase, Phase::Break);

        f.clock.advance(5 * MINUTE);
        let update = service.tick().expect("break tick");
        assert_eq!(update.events, vec![TimerEvent::BreakCompleted]);
        assert_eq!(update.snapshot.state, TimerState::Idle);
        assert_eq!(update.snapshot.phase, Phase::Work);
    }

    #[test]
    fn skip_break_emits_event() {
        let f = fixture();
        let mut service = f.start();
        f.clock.advance(25 * MINUTE);
        service.tick().expect("work tick");
        service.start_break().expect("break");

        let update = service.skip_break().expect("skip");
        assert_eq!(update.events, vec![TimerEvent::BreakSkipped]);
        assert_eq!(update.snapshot.phase, Phase::Work);
    }

    #[test]
    fn work_minutes_cannot_change_while_running() {
        let f = fixture();
        let mut service = f.start();
        assert!(!service.set_work_minutes(30).expect("set"));
        service.reset().expect("reset");
        assert!(service.set_work_minutes(30).expect("set"));
        assert_eq!(service.snapshot().work_minutes, 30);
    }
}
