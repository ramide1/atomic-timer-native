use thiserror::Error;

/// Errores del núcleo de Atomic Timer.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("error de base de datos: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("estado inválido: {0}")]
    InvalidState(String),

    #[error("saldo de puntos insuficiente: disponible {available}, requerido {required}")]
    InsufficientPoints { available: i32, required: i32 },

    #[error("no se encontró {entity} con id {id}")]
    NotFound { entity: &'static str, id: i64 },

    #[error("conexión bloqueada por un hilo que terminó de forma anormal")]
    LockPoisoned,
}

pub type CoreResult<T> = Result<T, CoreError>;
