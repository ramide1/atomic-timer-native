//! Persistencia real: archivo SQLite, cascadas y consultas agregadas.

use atomictimer_core::Database;
use atomictimer_core::domain::{
    PointsTransaction, Reward, RewardCategory, ScheduledTask, Task, TransactionType,
};
use atomictimer_core::points::PointsEngine;
use atomictimer_core::repository::points::PointsRepository;
use atomictimer_core::repository::pomodoro::PomodoroRepository;
use atomictimer_core::repository::reward::RewardRepository;
use atomictimer_core::repository::scheduled_task::ScheduledTaskRepository;
use atomictimer_core::repository::stats::daily_stats;
use atomictimer_core::repository::task::TaskRepository;

fn scheduled(task_id: i64, start: (u8, u8), end: (u8, u8)) -> ScheduledTask {
    ScheduledTask {
        id: None,
        task_id,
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
fn data_survives_reopen_and_cascades_on_delete() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("atomic-timer.db");

    {
        let db = Database::open(&path).expect("open");
        db.with_tx(|tx| {
            let task_id = TaskRepository::insert(tx, &Task::new("Informe", 0))?;
            ScheduledTaskRepository::insert(tx, &scheduled(task_id, (9, 0), (10, 0)))?;
            Ok(())
        })
        .expect("seed");
    }

    let db = Database::open(&path).expect("reopen");
    let tasks = db.with_conn(TaskRepository::list_all).expect("list");
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].name, "Informe");

    let task_id = tasks[0].id.expect("id");
    db.with_conn(|conn| TaskRepository::delete(conn, task_id))
        .expect("delete");
    let remaining = db
        .with_conn(|conn| ScheduledTaskRepository::list_by_date(conn, 0))
        .expect("scheduled");
    assert!(remaining.is_empty(), "la FK debe borrar en cascada");
}

#[test]
fn scheduled_tasks_are_listed_in_time_order() {
    let db = Database::open_in_memory().expect("db");
    db.with_tx(|tx| {
        let task_id = TaskRepository::insert(tx, &Task::new("Tarea", 0))?;
        ScheduledTaskRepository::insert(tx, &scheduled(task_id, (11, 0), (12, 0)))?;
        ScheduledTaskRepository::insert(tx, &scheduled(task_id, (9, 30), (10, 0)))?;
        Ok(())
    })
    .expect("seed");

    let list = db
        .with_conn(|conn| ScheduledTaskRepository::list_by_date(conn, 0))
        .expect("list");
    assert_eq!(list[0].start_time_string(), "09:30");
    assert_eq!(list[1].start_time_string(), "11:00");
}

#[test]
fn points_filters_and_totals() {
    let db = Database::open_in_memory().expect("db");
    db.with_tx(|tx| {
        PointsEngine::award_pomodoro(tx, 25, None, 100)?;
        PointsEngine::award_pomodoro(tx, 5, None, 200)?;
        PointsRepository::insert(
            tx,
            &PointsTransaction::new(-10, TransactionType::Spent, "Recompensa", 300),
        )?;
        Ok(())
    })
    .expect("seed");

    assert_eq!(db.with_conn(PointsRepository::total).expect("total"), 34);
    assert_eq!(
        db.with_conn(|conn| PointsRepository::total_between(conn, 0, 150))
            .expect("between"),
        37
    );
    assert_eq!(
        db.with_conn(|conn| PointsRepository::earned_between(conn, 0, 1_000))
            .expect("earned"),
        44
    );
    assert_eq!(
        db.with_conn(|conn| PointsRepository::spent_between(conn, 0, 1_000))
            .expect("spent"),
        10,
        "el gasto se informa en positivo"
    );
    let earned = db
        .with_conn(|conn| PointsRepository::list_by_type(conn, TransactionType::Earned))
        .expect("by type");
    assert_eq!(earned.len(), 2);
}

#[test]
fn daily_stats_aggregate_tasks_and_sessions() {
    let db = Database::open_in_memory().expect("db");
    db.with_tx(|tx| {
        let task_id = TaskRepository::insert(tx, &Task::new("Tarea", 0))?;
        let done_id = ScheduledTaskRepository::insert(tx, &scheduled(task_id, (9, 0), (10, 0)))?;
        let skipped_id =
            ScheduledTaskRepository::insert(tx, &scheduled(task_id, (10, 0), (11, 0)))?;
        ScheduledTaskRepository::complete(tx, done_id, 10, 20, 20)?;
        ScheduledTaskRepository::skip(tx, skipped_id)?;
        PomodoroRepository::insert(
            tx,
            &atomictimer_core::domain::PomodoroSession {
                id: None,
                scheduled_task_id: done_id,
                work_minutes_configured: 25,
                break_minutes_configured: 5,
                actual_work_ms: 600_000,
                actual_break_ms: 60_000,
                completed_pomodoros: 2,
                is_completed: true,
                started_at: 500,
                ended_at: Some(900),
            },
        )?;
        Ok(())
    })
    .expect("seed");

    let stats = db
        .with_conn(|conn| daily_stats(conn, 0, 0, 1_000))
        .expect("stats");
    assert_eq!(stats.total_scheduled, 2);
    assert_eq!(stats.completed, 1);
    assert_eq!(stats.skipped, 1);
    assert_eq!(stats.points_earned, 20);
    assert_eq!(stats.total_work_ms, 600_000);
    assert_eq!(stats.completed_pomodoros, 2);
    assert!((stats.completion_rate() - 0.5).abs() < f32::EPSILON);
}

#[test]
fn reward_crud_by_category() {
    let db = Database::open_in_memory().expect("db");
    let id = db
        .with_conn(|conn| {
            RewardRepository::insert(
                conn,
                &Reward {
                    id: None,
                    name: "Siesta".into(),
                    description: String::new(),
                    category: RewardCategory::Time,
                    cost_points: 50,
                    icon_emoji: "😴".into(),
                    is_unlocked: false,
                    purchased_at: None,
                    created_at: 0,
                },
            )
        })
        .expect("insert");

    let by_category = db
        .with_conn(|conn| RewardRepository::list_by_category(conn, RewardCategory::Time))
        .expect("list");
    assert_eq!(by_category.len(), 1);

    db.with_conn(|conn| RewardRepository::unlock(conn, id, 1_000))
        .expect("unlock");
    let unlocked = db
        .with_conn(RewardRepository::list_unlocked)
        .expect("unlocked");
    assert_eq!(unlocked.len(), 1);
    assert_eq!(unlocked[0].purchased_at, Some(1_000));

    assert!(
        db.with_conn(|conn| RewardRepository::delete(conn, id))
            .expect("delete")
    );
}
