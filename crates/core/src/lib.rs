//! Núcleo de Atomic Timer: dominio puro, independiente de Android.
//!
//! Aquí viven los modelos, la persistencia (SQLite), el motor del pomodoro y el
//! sistema de puntos. Debe poder compilarse y testearse en desktop.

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
