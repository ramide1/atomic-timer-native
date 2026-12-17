//! Propiedades del motor del timer: invariantes que deben cumplirse ante
//! cualquier secuencia de operaciones.

use atomictimer_core::timer::{MS_PER_MINUTE, TimerEngine, TimerState};
use proptest::prelude::*;

#[derive(Debug, Clone)]
enum Op {
    Start,
    Pause,
    Resume,
    StartBreak,
    SkipBreak,
    Reset,
    SetWork(u32),
    SetBreak(u32),
    Tick(i64),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::Start),
        Just(Op::Pause),
        Just(Op::Resume),
        Just(Op::StartBreak),
        Just(Op::SkipBreak),
        Just(Op::Reset),
        (1u32..200).prop_map(Op::SetWork),
        (1u32..60).prop_map(Op::SetBreak),
        (0i64..3_600_000).prop_map(Op::Tick),
    ]
}

proptest! {
    #[test]
    fn invariants_hold(ops in proptest::collection::vec(op(), 0..300)) {
        let mut engine = TimerEngine::new(25, 5);
        let mut now = 0i64;
        let mut previous_completed = 0u32;

        for op in ops {
            now += 1_000;
            match op {
                Op::Start => engine.start(now),
                Op::Pause => { engine.pause(now); }
                Op::Resume => engine.resume(now),
                Op::StartBreak => { engine.start_break(now); }
                Op::SkipBreak => { engine.skip_break(); }
                Op::Reset => engine.reset(),
                Op::SetWork(minutes) => { engine.set_work_minutes(minutes); }
                Op::SetBreak(minutes) => { engine.set_break_minutes(minutes); }
                Op::Tick(delta) => { engine.tick(now + delta); }
            }

            prop_assert!(engine.remaining_ms() >= 0);
            prop_assert!(engine.remaining_ms() <= engine.total_ms());
            prop_assert!(engine.completed_pomodoros() >= previous_completed);
            prop_assert!(!(engine.state() == TimerState::Running && engine.remaining_ms() == 0));
            prop_assert!((5..=120).contains(&engine.work_minutes()));
            prop_assert!((1..=30).contains(&engine.break_minutes()));
            previous_completed = engine.completed_pomodoros();
        }
    }

    #[test]
    fn work_time_never_exceeds_a_single_block(
        deltas in proptest::collection::vec(0i64..10_000_000, 1..50),
    ) {
        let mut engine = TimerEngine::new(25, 5);
        engine.start(0);
        let mut now = 0;
        for delta in deltas {
            now += delta;
            engine.tick(now);
        }
        prop_assert!(engine.total_work_ms() <= 25 * MS_PER_MINUTE);
        prop_assert!(engine.completed_pomodoros() <= 1);
    }
}
