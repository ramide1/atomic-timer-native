//! Núcleo de Atomic Timer: dominio puro, independiente de Android.
//!
//! Aquí viven los modelos, la persistencia (SQLite), el motor del pomodoro y el
//! sistema de puntos. Debe poder compilarse y testearse en desktop.

pub mod analytics;
pub mod db;
pub mod domain;
pub mod error;
pub mod points;
pub mod repository;
pub mod timer;

pub use db::Database;
pub use domain::*;
pub use error::{CoreError, CoreResult};

/// Versión del núcleo, tomada del manifiesto del crate.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_not_empty() {
        assert!(!super::version().is_empty());
    }
}
