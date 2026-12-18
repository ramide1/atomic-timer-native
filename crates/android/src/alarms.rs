//! Puente JNI hacia el shell Kotlin de plataforma (`TimerAlarms`).
//!
//! Rust es dueño del estado del timer; Kotlin es dueño de las APIs de Android.
//! Cada sincronización de alarma cruza esta frontera con una llamada estática.

use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};

use atomictimer_app::PlatformAlarms;

pub struct JniAlarms;

impl PlatformAlarms for JniAlarms {
    fn schedule(&self, trigger_at_ms: i64, title: &str, body: &str) {
        let _ = with_context(|env, context| {
            let title = env.new_string(title)?;
            let body = env.new_string(body)?;
            let title: JObject = title.into();
            let body: JObject = body.into();
            env.call_static_method(
                "com/atomictimer/TimerAlarms",
                "schedule",
                "(Landroid/content/Context;JLjava/lang/String;Ljava/lang/String;)V",
                &[
                    JValue::Object(context),
                    JValue::Long(trigger_at_ms),
                    JValue::Object(&title),
                    JValue::Object(&body),
                ],
            )?;
            Ok(())
        });
    }

    fn cancel(&self) {
        let _ = with_context(|env, context| {
            env.call_static_method(
                "com/atomictimer/TimerAlarms",
                "cancel",
                "(Landroid/content/Context;)V",
                &[JValue::Object(context)],
            )?;
            Ok(())
        });
    }

    fn ensure_permissions(&self) {
        let _ = with_context(|env, context| {
            env.call_static_method(
                "com/atomictimer/TimerAlarms",
                "ensurePermissions",
                "(Landroid/app/Activity;)V",
                &[JValue::Object(context)],
            )?;
            Ok(())
        });
    }
}

/// Ejecuta `action` con el Context de Android que inicializó android-activity.
fn with_context<T>(
    action: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> jni::errors::Result<T>,
) -> Option<T> {
    let android = ndk_context::android_context();
    // SAFETY: android-activity inicializó el contexto con un JavaVM y una
    // referencia global válidos que viven todo el proceso.
    let vm = unsafe { JavaVM::from_raw(android.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    // SAFETY: la referencia es global y propiedad de ndk-context; no la liberamos.
    let global = unsafe { JObject::from_raw(android.context().cast()) };
    let local = env.new_local_ref(&global).ok()?;
    std::mem::forget(global);
    action(&mut env, &local).ok()
}
