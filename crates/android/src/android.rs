//! Arranque de la app en Android.

use std::path::PathBuf;
use std::sync::Arc;

use crate::alarms::JniAlarms;

pub fn main(app: slint::android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("AtomicTimer"),
    );

    let data_dir = data_dir(&app);
    std::fs::create_dir_all(&data_dir).expect("no se pudo crear el directorio de datos");
    log::info!("datos de la app en {}", data_dir.display());

    slint::android::init(app).expect("no se pudo iniciar el backend Android de Slint");

    let alarms: Arc<dyn atomictimer_app::PlatformAlarms> = Arc::new(JniAlarms);
    if let Err(error) = atomictimer_app::run_with_alarms(&data_dir.join("atomic-timer.db"), alarms)
    {
        log::error!("error corriendo Atomic Timer: {error}");
    }
}

fn data_dir(app: &slint::android::AndroidApp) -> PathBuf {
    app.internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/atomic-timer"))
}
