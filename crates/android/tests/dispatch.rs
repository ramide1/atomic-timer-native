//! Tests del dispatcher Kotlin ↔ Rust sin Android: misma API que usa la app.

use std::sync::Arc;

use atomictimer_android::Core;
use atomictimer_core::timer::ManualClock;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

fn call(core: &Core, method: &str, args: Value) -> Value {
    let raw = core.dispatch(method, &args.to_string());
    let response: Value = serde_json::from_str(&raw).expect("respuesta JSON");
    assert_eq!(response["ok"], true, "respuesta: {raw}");
    response["data"].clone()
}

fn call_error(core: &Core, method: &str, args: Value) -> String {
    let raw = core.dispatch(method, &args.to_string());
    let response: Value = serde_json::from_str(&raw).expect("respuesta JSON");
    assert_eq!(response["ok"], false, "respuesta: {raw}");
    response["error"].as_str().expect("error").to_string()
}

fn task_json(name: &str) -> Value {
    json!({
        "id": null,
        "name": name,
        "description": "desc",
        "category": "estudio",
        "color_hex": "#FF6D3A",
        "emoji": "📚",
        "pomodoro_work_minutes": 25,
        "pomodoro_break_minutes": 5,
        "base_points": 10,
        "difficulty": 1.0,
        "is_active": true,
        "created_at": 0,
        "updated_at": 0
    })
}

fn scheduled_json(task_id: i64) -> Value {
    json!({
        "id": null,
        "task_id": task_id,
        "scheduled_date": 0,
        "start_hour": 9,
        "start_minute": 0,
        "end_hour": 10,
        "end_minute": 0,
        "is_completed": false,
        "is_skipped": false,
        "actual_start_ms": null,
        "actual_end_ms": null,
        "points_earned": 0,
        "created_at": 0
    })
}

#[test]
fn task_crud_roundtrip() {
    let core = Core::in_memory();

    let id = call(&core, "tasks.insert", json!({"task": task_json("Leer")}))
        .as_i64()
        .expect("id");
    assert!(id > 0);

    let tasks = call(&core, "tasks.list_active", json!({}));
    assert_eq!(tasks.as_array().expect("lista").len(), 1);
    assert_eq!(tasks[0]["name"], "Leer");

    let task = call(&core, "tasks.get", json!({"id": id}));
    assert_eq!(task["category"], "estudio");

    let mut updated = task_json("Leer más");
    updated["id"] = json!(id);
    call(&core, "tasks.update", json!({"task": updated}));
    let task = call(&core, "tasks.get", json!({"id": id}));
    assert_eq!(task["name"], "Leer más");

    assert_eq!(call(&core, "tasks.active_count", json!({})), 1);
    assert_eq!(call(&core, "tasks.delete", json!({"id": id})), true);
    assert_eq!(call(&core, "tasks.active_count", json!({})), 0);
}

#[test]
fn unknown_method_and_missing_args_are_reported() {
    let core = Core::in_memory();
    assert!(call_error(&core, "nope.method", json!({})).contains("desconocido"));
    assert!(call_error(&core, "tasks.get", json!({})).contains("id"));
    assert!(call_error(&core, "tasks.insert", json!({"task": {"name": 1}})).contains("inválido"));
}

#[test]
fn scheduled_task_crud_and_config() {
    let core = Core::in_memory();
    let task_id = call(&core, "tasks.insert", json!({"task": task_json("Correr")}))
        .as_i64()
        .expect("id");
    let scheduled_id = call(
        &core,
        "scheduled.insert",
        json!({"scheduled": scheduled_json(task_id)}),
    )
    .as_i64()
    .expect("scheduled id");

    let list = call(&core, "scheduled.list_by_date", json!({"date": 0}));
    assert_eq!(list.as_array().expect("lista").len(), 1);

    let config = call(
        &core,
        "scheduled.pomodoro_config",
        json!({"id": scheduled_id}),
    );
    assert_eq!(config, json!([25, 5]));

    call(
        &core,
        "scheduled.complete",
        json!({"id": scheduled_id, "actual_start_ms": 1, "actual_end_ms": 2, "points_earned": 20}),
    );
    assert_eq!(
        call(
            &core,
            "scheduled.completed_count_for_date",
            json!({"date": 0})
        ),
        1
    );
}

#[test]
fn timer_awards_points_and_restores_after_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("atomic-timer.db");
    let clock = Arc::new(ManualClock::new(1_000_000));

    let (scheduled_id, first_session) = {
        let core = Core::open(&path).expect("open").with_clock(clock.clone());
        let task_id = call(
            &core,
            "tasks.insert",
            json!({"task": task_json("Estudiar")}),
        )
        .as_i64()
        .expect("id");
        let scheduled_id = call(
            &core,
            "scheduled.insert",
            json!({"scheduled": scheduled_json(task_id)}),
        )
        .as_i64()
        .expect("scheduled");

        let snapshot = call(
            &core,
            "timer.start_for_scheduled",
            json!({"scheduled_task_id": scheduled_id}),
        );
        assert_eq!(snapshot["state"], "running");
        assert_eq!(snapshot["work_minutes"], 25);
        (scheduled_id, snapshot)
    };
    assert_eq!(first_session["phase"], "work");

    // La app "se cierra": pasa el tiempo y se reabre.
    clock.advance(26 * MINUTE);
    let core = Core::open(&path).expect("reopen").with_clock(clock.clone());
    let update = call(&core, "timer.restore", json!({}));
    assert_eq!(update["points_awarded"], 37);
    assert_eq!(update["snapshot"]["state"], "completed");
    assert_eq!(call(&core, "points.total", json!({})), 37);

    // Restaurar otra vez no duplica los puntos.
    let second = Core::open(&path).expect("reopen").with_clock(clock.clone());
    let update = call(&second, "timer.restore", json!({}));
    assert_eq!(update["points_awarded"], 0);
    assert_eq!(call(&second, "points.total", json!({})), 37);

    // Cerrar la sesión archiva el historial.
    let archived = call(&second, "timer.finish", json!({}));
    assert!(archived.as_i64().is_some());
    assert_eq!(call(&second, "timer.snapshot", json!({})), Value::Null);
    let _ = scheduled_id;
}

#[test]
fn settings_and_rewards_roundtrip() {
    let core = Core::in_memory();
    call(
        &core,
        "settings.set_int",
        json!({"key": "theme", "value": 1}),
    );
    assert_eq!(call(&core, "settings.get_int", json!({"key": "theme"})), 1);
    call(&core, "settings.set", json!({"key": "lang", "value": "es"}));
    assert_eq!(call(&core, "settings.get", json!({"key": "lang"})), "es");

    let reward_id = call(
        &core,
        "rewards.insert",
        json!({"reward": {
            "id": null, "name": "Helado", "description": "", "category": "TIME",
            "cost_points": 30, "icon_emoji": "🍦", "is_unlocked": false,
            "purchased_at": null, "created_at": 0
        }}),
    )
    .as_i64()
    .expect("reward");

    assert!(
        call_error(
            &core,
            "points.purchase_reward",
            json!({"reward_id": reward_id, "now": 1})
        )
        .contains("insuficiente")
    );

    call(
        &core,
        "points.insert",
        json!({"transaction": {
            "id": null, "amount": 50, "kind": "earned", "description": "test",
            "related_task_id": null, "related_scheduled_task_id": null, "created_at": 0
        }}),
    );
    let purchase = call(
        &core,
        "points.purchase_reward",
        json!({"reward_id": reward_id, "now": 5}),
    );
    assert_eq!(purchase["balance_after"], 20);
    let reward = call(&core, "rewards.get", json!({"id": reward_id}));
    assert_eq!(reward["is_unlocked"], true);
}
