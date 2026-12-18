use serde::{Deserialize, Serialize};

/// Categoría de una recompensa canjeable con puntos.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum RewardCategory {
    Time,
    Aesthetic,
    Functional,
    Achievement,
}

impl RewardCategory {
    pub const ALL: [Self; 4] = [
        Self::Time,
        Self::Aesthetic,
        Self::Functional,
        Self::Achievement,
    ];

    /// Representación persistida (compatible con la v1 en Kotlin).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Time => "TIME",
            Self::Aesthetic => "AESTHETIC",
            Self::Functional => "FUNCTIONAL",
            Self::Achievement => "ACHIEVEMENT",
        }
    }

    #[must_use]
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Time => "Tiempo",
            Self::Aesthetic => "Estética",
            Self::Functional => "Funcional",
            Self::Achievement => "Logro",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_uppercase().as_str() {
            "TIME" => Some(Self::Time),
            "AESTHETIC" => Some(Self::Aesthetic),
            "FUNCTIONAL" => Some(Self::Functional),
            "ACHIEVEMENT" => Some(Self::Achievement),
            _ => None,
        }
    }
}

/// Recompensa que el usuario puede desbloquear gastando puntos.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Reward {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub category: RewardCategory,
    pub cost_points: i32,
    pub icon_emoji: String,
    pub is_unlocked: bool,
    pub purchased_at: Option<i64>,
    pub created_at: i64,
}
