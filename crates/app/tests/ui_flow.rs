//! Tests de integración de la UI con el backend de testing de Slint.
//!
//! Todo corre en un único test: el backend de Slint queda atado al hilo que lo
//! inicializa, así que cada escenario se ejecuta secuencialmente con su propia
//! base en memoria.

use std::sync::Arc;

use atomictimer_app::{ScheduleDraft, TaskDraft, build_ui};
use atomictimer_core::db::Database;
use atomictimer_core::repository::scheduled_task::ScheduledTaskRepository;
use atomictimer_core::repository::task::TaskRepository;
use slint::Model;

#[test]
fn ui_flows() {
    i_slint_backend_testing::init_no_event_loop();

    navigation_between_tabs();
    create_task_with_schedule();
    invalid_schedule_time_rolls_back_and_stays_on_form();
    completing_scheduled_task_awards_points();
    schedule_dialog_adds_another_slot();
}

fn draft(name: &str) -> TaskDraft {
    TaskDraft {
        name: name.into(),
        description: "".into(),
        category: "estudio".into(),
        emoji: "📚".into(),
        work_minutes: 25,
        break_minutes: 5,
        base_points: 10,
        difficulty: 1,
        schedule_enabled: true,
        schedule_start: "09:00".into(),
        schedule_end: "10:00".into(),
    }
}

fn navigation_between_tabs() {
    let db = Arc::new(Database::open_in_memory().expect("db"));
    let ui = build_ui(db);

    ui.invoke_navigate(1);
    assert_eq!(ui.get_screen(), 1);
    ui.invoke_navigate(2);
    assert_eq!(ui.get_screen(), 2);
    ui.invoke_navigate(3);
    assert_eq!(ui.get_screen(), 3);
    ui.invoke_navigate(0);
    assert_eq!(ui.get_screen(), 0);
}

fn create_task_with_schedule() {
    let db = Arc::new(Database::open_in_memory().expect("db"));
    let ui = build_ui(Arc::clone(&db));

    ui.invoke_add_task();
    assert_eq!(ui.get_screen(), 5);

    ui.invoke_save_task(draft("Leer 20 páginas"));
    assert_eq!(ui.get_screen(), 1);
    assert_eq!(ui.get_tasks().row_count(), 1);
    assert_eq!(
        ui.get_tasks().row_data(0).expect("tarea").name,
        "Leer 20 páginas"
    );

    let scheduled = db
        .with_conn(|conn| ScheduledTaskRepository::list_by_date(conn, today_start_ms()))
        .expect("programadas");
    assert_eq!(scheduled.len(), 1);
}

fn invalid_schedule_time_rolls_back_and_stays_on_form() {
    let db = Arc::new(Database::open_in_memory().expect("db"));
    let ui = build_ui(Arc::clone(&db));

    ui.invoke_add_task();
    ui.invoke_save_task(TaskDraft {
        schedule_start: "99:99".into(),
        ..draft("Tarea inválida")
    });

    assert_eq!(ui.get_screen(), 5);
    assert!(!ui.get_toast().is_empty());
    let count = db.with_conn(TaskRepository::active_count).expect("count");
    assert_eq!(count, 0, "la transacción debe revertir la tarea");
}

fn completing_scheduled_task_awards_points() {
    let db = Arc::new(Database::open_in_memory().expect("db"));
    let ui = build_ui(Arc::clone(&db));

    ui.invoke_add_task();
    ui.invoke_save_task(draft("Estudiar"));
    assert_eq!(ui.get_total_points(), 0);

    let scheduled_id = db
        .with_conn(|conn| {
            let list = ScheduledTaskRepository::list_by_date(conn, today_start_ms())?;
            Ok(list.first().and_then(|item| item.id).unwrap_or(0))
        })
        .expect("scheduled");
    assert!(scheduled_id > 0);

    ui.invoke_complete_scheduled(scheduled_id as i32);
    // 60 minutos de franja → 90 puntos
    assert_eq!(ui.get_total_points(), 90);
}

fn schedule_dialog_adds_another_slot() {
    let db = Arc::new(Database::open_in_memory().expect("db"));
    let ui = build_ui(Arc::clone(&db));

    ui.invoke_add_task();
    ui.invoke_save_task(draft("Correr"));
    let task_id = ui.get_tasks().row_data(0).expect("tarea").task_id;
    assert!(task_id > 0);

    ui.invoke_open_schedule();
    assert!(ui.get_show_schedule_dialog());
    ui.invoke_pick_task(task_id);
    ui.invoke_save_schedule(ScheduleDraft {
        task_id,
        start_time: "11:00".into(),
        end_time: "12:00".into(),
    });
    assert!(!ui.get_show_schedule_dialog());

    let scheduled = db
        .with_conn(|conn| ScheduledTaskRepository::list_by_date(conn, today_start_ms()))
        .expect("programadas");
    assert_eq!(scheduled.len(), 2);
}

/// Inicio del día actual en millis, tal como lo guarda la app.
fn today_start_ms() -> i64 {
    use chrono::TimeZone;
    let now = chrono::Local::now();
    let naive = now.date_naive().and_hms_opt(0, 0, 0).expect("medianoche");
    chrono::Local
        .from_local_datetime(&naive)
        .earliest()
        .expect("fecha local")
        .timestamp_millis()
}
