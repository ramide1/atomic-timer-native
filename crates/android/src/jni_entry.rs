//! Entrada JNI: traduce las llamadas de `com.atomictimer.data.RustCore`
//! al dispatcher de `bridge`.

use std::sync::OnceLock;

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring};

use crate::bridge::Core;

static CORE: OnceLock<Core> = OnceLock::new();

/// `RustCore.initialize(dbPath)`: abre la base una sola vez por proceso.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_atomictimer_data_RustCore_initialize(
    mut env: JNIEnv,
    _class: JClass,
    db_path: JString,
) -> jboolean {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("AtomicTimer"),
    );
    let path: String = match env.get_string(&db_path) {
        Ok(value) => value.into(),
        Err(error) => {
            log::error!("ruta de base inválida: {error}");
            return 0;
        }
    };
    match Core::open(&path) {
        Ok(core) => {
            let _ = CORE.set(core);
            1
        }
        Err(error) => {
            log::error!("no se pudo abrir la base {path}: {error}");
            let _ = env.throw_new("java/lang/RuntimeException", error.to_string());
            0
        }
    }
}

/// `RustCore.call(method, argsJson)`: dispatcher único.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_atomictimer_data_RustCore_call(
    mut env: JNIEnv,
    _class: JClass,
    method: JString,
    args: JString,
) -> jstring {
    let method: String = match env.get_string(&method) {
        Ok(value) => value.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    let args: String = match env.get_string(&args) {
        Ok(value) => value.into(),
        Err(_) => return std::ptr::null_mut(),
    };

    let response = match CORE.get() {
        Some(core) => {
            // Un panic del core no debe tumbar el proceso Android entero.
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                core.dispatch(&method, &args)
            }))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"panic en el core Rust"}"#.to_string())
        }
        None => r#"{"ok":false,"error":"el core no está inicializado"}"#.to_string(),
    };

    env.new_string(response)
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}
