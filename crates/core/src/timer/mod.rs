//! Motor del pomodoro: reloj inyectable, máquina de estados y servicio persistente.

pub mod clock;
pub mod engine;
pub mod service;

pub use clock::{Clock, ManualClock, SystemClock};
pub use engine::{
    ActiveTimer, MAX_BREAK_MINUTES, MAX_WORK_MINUTES, MIN_BREAK_MINUTES, MIN_WORK_MINUTES,
    MS_PER_MINUTE, Phase, TimerEngine, TimerEvent, TimerSnapshot, TimerState,
};
pub use service::{TimerService, TimerUpdate};
