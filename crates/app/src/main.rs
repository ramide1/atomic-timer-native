use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = std::env::var_os("ATOMIC_TIMER_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut path = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default();
            path.push(".local/share/atomic-timer");
            path
        });
    std::fs::create_dir_all(&data_dir)?;
    atomictimer_app::run(&data_dir.join("atomic-timer.db"))
}
