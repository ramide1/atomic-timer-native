//! Puente entre la app Android (Kotlin/Compose) y el core de Atomic Timer.
//!
//! La app llama a `RustCore.call(method, argsJson)`, que despacha al core y
//! devuelve un sobre JSON. Todo el estado (SQLite, timer, puntos) vive en Rust.

pub mod bridge;

pub use bridge::Core;

#[cfg(target_os = "android")]
mod jni_entry;
