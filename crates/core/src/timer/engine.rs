//! Motor del pomodoro: máquina de estados pura, sin base de datos ni reloj real.

use crate::error::{CoreError, CoreResult};

pub const MS_PER_MINUTE: i64 = 60_000;
pub const MIN_WORK_MINUTES: u32 = 5;
pub const MAX_WORK_MINUTES: u32 = 120;
pub const MIN_BREAK_MINUTES: u32 = 1;
pub const MAX_BREAK_MINUTES: u32 = 30;

/// Fase actual del ciclo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    Break,
}

impl Phase {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Break => "break",
        }
    }

    pub fn parse(value: &str) -> CoreResult<Self> {
        match value {
            "work" => Ok(Self::Work),
            "break" => Ok(Self::Break),
            other => Err(CoreError::InvalidState(format!(
                "fase desconocida: {other}"
            ))),
        }
    }
}

/// Estado del contador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    Running,
    Paused,
    Completed,
}

impl TimerState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Completed => "completed",
        }
    }

    pub fn parse(value: &str) -> CoreResult<Self> {
        match value {
            "idle" => Ok(Self::Idle),
            "running" => Ok(Self::Running),
            "paused" => Ok(Self::Paused),
            "completed" => Ok(Self::Completed),
            other => Err(CoreError::InvalidState(format!(
                "estado desconocido: {other}"
            ))),
        }
    }
}

/// Eventos producidos al avanzar el reloj.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimerEvent {
    Tick {
        remaining_ms: i64,
    },
    WorkCompleted {
        completed_pomodoros: u32,
        work_ms: i64,
    },
    BreakCompleted,
    BreakSkipped,
}

/// Estado serializable del motor, tal como se persiste en SQLite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerSnapshot {
    pub phase: Phase,
    pub state: TimerState,
    pub work_minutes: u32,
    pub break_minutes: u32,
    pub remaining_ms: i64,
    pub total_ms: i64,
    pub completed_pomodoros: u32,
    pub total_work_ms: i64,
    pub total_break_ms: i64,
    pub last_tick_at: Option<i64>,
}

/// Timer vivo junto con la sesión a la que pertenece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveTimer {
    pub scheduled_task_id: i64,
    pub started_at: i64,
    pub snapshot: TimerSnapshot,
}

fn clamp_work(minutes: u32) -> u32 {
    minutes.clamp(MIN_WORK_MINUTES, MAX_WORK_MINUTES)
}

fn clamp_break(minutes: u32) -> u32 {
    minutes.clamp(MIN_BREAK_MINUTES, MAX_BREAK_MINUTES)
}

/// Máquina de estados del pomodoro.
///
/// El avance se calcula por diferencia de tiempos (no por cantidad de ticks),
/// así que recuperarse tras un cierre de la app es simplemente un `tick` con el
/// reloj actual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerEngine {
    phase: Phase,
    state: TimerState,
    work_minutes: u32,
    break_minutes: u32,
    remaining_ms: i64,
    total_ms: i64,
    completed_pomodoros: u32,
    total_work_ms: i64,
    total_break_ms: i64,
    last_tick_at: Option<i64>,
}

impl TimerEngine {
    #[must_use]
    pub fn new(work_minutes: u32, break_minutes: u32) -> Self {
        let work_minutes = clamp_work(work_minutes);
        let break_minutes = clamp_break(break_minutes);
        let total = i64::from(work_minutes) * MS_PER_MINUTE;
        Self {
            phase: Phase::Work,
            state: TimerState::Idle,
            work_minutes,
            break_minutes,
            remaining_ms: total,
            total_ms: total,
            completed_pomodoros: 0,
            total_work_ms: 0,
            total_break_ms: 0,
            last_tick_at: None,
        }
    }

    #[must_use]
    pub fn from_snapshot(snapshot: TimerSnapshot) -> Self {
        Self {
            phase: snapshot.phase,
            state: snapshot.state,
            work_minutes: clamp_work(snapshot.work_minutes),
            break_minutes: clamp_break(snapshot.break_minutes),
            remaining_ms: snapshot.remaining_ms.max(0),
            total_ms: snapshot.total_ms.max(0),
            completed_pomodoros: snapshot.completed_pomodoros,
            total_work_ms: snapshot.total_work_ms,
            total_break_ms: snapshot.total_break_ms,
            last_tick_at: snapshot.last_tick_at,
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> TimerSnapshot {
        TimerSnapshot {
            phase: self.phase,
            state: self.state,
            work_minutes: self.work_minutes,
            break_minutes: self.break_minutes,
            remaining_ms: self.remaining_ms,
            total_ms: self.total_ms,
            completed_pomodoros: self.completed_pomodoros,
            total_work_ms: self.total_work_ms,
            total_break_ms: self.total_break_ms,
            last_tick_at: self.last_tick_at,
        }
    }

    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    #[must_use]
    pub fn state(&self) -> TimerState {
        self.state
    }

    #[must_use]
    pub fn work_minutes(&self) -> u32 {
        self.work_minutes
    }

    #[must_use]
    pub fn break_minutes(&self) -> u32 {
        self.break_minutes
    }

    #[must_use]
    pub fn remaining_ms(&self) -> i64 {
        self.remaining_ms
    }

    #[must_use]
    pub fn total_ms(&self) -> i64 {
        self.total_ms
    }

    #[must_use]
    pub fn completed_pomodoros(&self) -> u32 {
        self.completed_pomodoros
    }

    #[must_use]
    pub fn total_work_ms(&self) -> i64 {
        self.total_work_ms
    }

    #[must_use]
    pub fn total_break_ms(&self) -> i64 {
        self.total_break_ms
    }

    /// Progreso de la fase actual, entre 0.0 y 1.0.
    #[must_use]
    pub fn progress(&self) -> f32 {
        if self.total_ms > 0 {
            1.0 - (self.remaining_ms as f32 / self.total_ms as f32)
        } else {
            0.0
        }
    }

    fn work_ms(&self) -> i64 {
        i64::from(self.work_minutes) * MS_PER_MINUTE
    }

    fn break_ms(&self) -> i64 {
        i64::from(self.break_minutes) * MS_PER_MINUTE
    }

    /// Arranca (o reanuda) el contador de trabajo.
    pub fn start(&mut self, now: i64) {
        match self.state {
            TimerState::Idle => {
                self.phase = Phase::Work;
                self.remaining_ms = self.work_ms();
                self.total_ms = self.work_ms();
                self.state = TimerState::Running;
                self.last_tick_at = Some(now);
            }
            TimerState::Paused => {
                self.state = TimerState::Running;
                self.last_tick_at = Some(now);
            }
            TimerState::Running | TimerState::Completed => {}
        }
    }

    /// Pausa acumulando el tiempo transcurrido. Devuelve los eventos que haya
    /// generado la acumulación (por ejemplo, si el trabajo terminó justo ahora).
    pub fn pause(&mut self, now: i64) -> Vec<TimerEvent> {
        if self.state != TimerState::Running {
            return Vec::new();
        }
        let events = self.tick(now);
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
        }
        events
    }

    /// Reanuda desde pausa.
    pub fn resume(&mut self, now: i64) {
        if self.state == TimerState::Paused {
            self.state = TimerState::Running;
            self.last_tick_at = Some(now);
        }
    }

    /// Avanza el reloj hasta `now`. Robusto a relojes que retroceden y a saltos
    /// grandes (recuperación tras reinicio).
    pub fn tick(&mut self, now: i64) -> Vec<TimerEvent> {
        if self.state != TimerState::Running {
            return Vec::new();
        }
        let last = self.last_tick_at.unwrap_or(now);
        let elapsed = (now - last).max(0).min(self.remaining_ms);
        self.last_tick_at = Some(now);
        if elapsed == 0 {
            return Vec::new();
        }

        self.remaining_ms -= elapsed;
        match self.phase {
            Phase::Work => self.total_work_ms += elapsed,
            Phase::Break => self.total_break_ms += elapsed,
        }

        if self.remaining_ms > 0 {
            return vec![TimerEvent::Tick {
                remaining_ms: self.remaining_ms,
            }];
        }

        self.remaining_ms = 0;
        match self.phase {
            Phase::Work => {
                self.completed_pomodoros += 1;
                self.state = TimerState::Completed;
                vec![TimerEvent::WorkCompleted {
                    completed_pomodoros: self.completed_pomodoros,
                    work_ms: self.total_work_ms,
                }]
            }
            Phase::Break => {
                self.phase = Phase::Work;
                self.state = TimerState::Idle;
                self.remaining_ms = self.work_ms();
                self.total_ms = self.work_ms();
                self.last_tick_at = None;
                vec![TimerEvent::BreakCompleted]
            }
        }
    }

    /// Inicia el descanso tras completar un bloque de trabajo.
    pub fn start_break(&mut self, now: i64) -> bool {
        if self.phase == Phase::Work && self.state == TimerState::Completed {
            self.phase = Phase::Break;
            self.state = TimerState::Running;
            self.remaining_ms = self.break_ms();
            self.total_ms = self.break_ms();
            self.last_tick_at = Some(now);
            true
        } else {
            false
        }
    }

    /// Saltea el descanso y vuelve al trabajo.
    pub fn skip_break(&mut self) -> bool {
        if self.phase == Phase::Break {
            self.phase = Phase::Work;
            self.state = TimerState::Idle;
            self.remaining_ms = self.work_ms();
            self.total_ms = self.work_ms();
            self.last_tick_at = None;
            true
        } else {
            false
        }
    }

    /// Vuelve al estado inicial conservando los pomodoros completados.
    pub fn reset(&mut self) {
        self.phase = Phase::Work;
        self.state = TimerState::Idle;
        self.remaining_ms = self.work_ms();
        self.total_ms = self.work_ms();
        self.last_tick_at = None;
    }

    /// Solo se puede cambiar con el timer detenido.
    pub fn set_work_minutes(&mut self, minutes: u32) -> bool {
        if self.state != TimerState::Idle {
            return false;
        }
        self.work_minutes = clamp_work(minutes);
        self.remaining_ms = self.work_ms();
        self.total_ms = self.work_ms();
        true
    }

    /// Se puede cambiar con el timer detenido o al terminar un bloque.
    pub fn set_break_minutes(&mut self, minutes: u32) -> bool {
        if self.state != TimerState::Idle && self.state != TimerState::Completed {
            return false;
        }
        self.break_minutes = clamp_break(minutes);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: i64 = 25 * MS_PER_MINUTE;

    #[test]
    fn counts_down_and_completes_work() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);

        let events = engine.tick(1_000);
        assert_eq!(
            events,
            vec![TimerEvent::Tick {
                remaining_ms: WORK - 1_000
            }]
        );
        assert_eq!(engine.state(), TimerState::Running);

        let events = engine.tick(WORK);
        assert!(matches!(
            events.as_slice(),
            [TimerEvent::WorkCompleted {
                completed_pomodoros: 1,
                ..
            }]
        ));
        assert_eq!(engine.state(), TimerState::Completed);
        assert_eq!(engine.remaining_ms(), 0);
        assert_eq!(engine.completed_pomodoros(), 1);
    }

    #[test]
    fn break_cycle_returns_to_idle() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);
        engine.tick(WORK);

        assert!(engine.start_break(WORK));
        assert_eq!(engine.phase(), Phase::Break);

        let events = engine.tick(WORK + 5 * MS_PER_MINUTE);
        assert_eq!(events, vec![TimerEvent::BreakCompleted]);
        assert_eq!(engine.state(), TimerState::Idle);
        assert_eq!(engine.phase(), Phase::Work);
        assert_eq!(engine.remaining_ms(), WORK);
    }

    #[test]
    fn pause_accrues_elapsed_time() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);

        let events = engine.pause(10_000);
        assert_eq!(
            events,
            vec![TimerEvent::Tick {
                remaining_ms: WORK - 10_000
            }]
        );
        assert_eq!(engine.state(), TimerState::Paused);
        assert_eq!(engine.remaining_ms(), WORK - 10_000);

        assert!(engine.tick(20_000).is_empty());
        assert_eq!(engine.remaining_ms(), WORK - 10_000);

        engine.resume(20_000);
        assert_eq!(
            engine.tick(25_000),
            vec![TimerEvent::Tick {
                remaining_ms: WORK - 15_000
            }]
        );
    }

    #[test]
    fn pause_at_completion_emits_work_completed() {
        let mut engine = TimerEngine::new(5, 1);
        engine.start(0);
        let events = engine.pause(5 * MS_PER_MINUTE);
        assert!(matches!(
            events.as_slice(),
            [TimerEvent::WorkCompleted { .. }]
        ));
        assert_eq!(engine.state(), TimerState::Completed);
    }

    #[test]
    fn backwards_clock_does_not_add_time() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(10_000);
        engine.tick(1_000);
        assert_eq!(engine.remaining_ms(), WORK);
    }

    #[test]
    fn skip_break_returns_to_work() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);
        engine.tick(WORK);
        engine.start_break(WORK);
        assert!(engine.skip_break());
        assert_eq!(engine.phase(), Phase::Work);
        assert_eq!(engine.state(), TimerState::Idle);
        assert_eq!(engine.remaining_ms(), WORK);
    }

    #[test]
    fn minutes_are_clamped() {
        let mut engine = TimerEngine::new(1, 100);
        assert_eq!(engine.work_minutes(), MIN_WORK_MINUTES);
        assert_eq!(engine.break_minutes(), MAX_BREAK_MINUTES);

        engine.set_work_minutes(1_000);
        assert_eq!(engine.work_minutes(), MAX_WORK_MINUTES);
        assert_eq!(
            engine.remaining_ms(),
            i64::from(MAX_WORK_MINUTES) * MS_PER_MINUTE
        );
    }

    #[test]
    fn work_minutes_only_change_when_idle() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);
        assert!(!engine.set_work_minutes(30));
        engine.reset();
        assert!(engine.set_work_minutes(30));
    }

    #[test]
    fn snapshot_roundtrip_preserves_state() {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);
        engine.tick(60_000);
        let restored = TimerEngine::from_snapshot(engine.snapshot());
        assert_eq!(restored, engine);
    }
}
