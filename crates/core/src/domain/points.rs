use serde::{Deserialize, Serialize};

/// Tipo de movimiento de puntos.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Earned,
    Spent,
    Bonus,
    Penalty,
}

impl TransactionType {
    /// Representación persistida (compatible con la v1 en Kotlin).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Earned => "earned",
            Self::Spent => "spent",
            Self::Bonus => "bonus",
            Self::Penalty => "penalty",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "earned" => Some(Self::Earned),
            "spent" => Some(Self::Spent),
            "bonus" => Some(Self::Bonus),
            "penalty" => Some(Self::Penalty),
            _ => None,
        }
    }
}

/// Movimiento del libro de puntos.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PointsTransaction {
    pub id: Option<i64>,
    pub amount: i32,
    pub kind: TransactionType,
    pub description: String,
    pub related_task_id: Option<i64>,
    pub related_scheduled_task_id: Option<i64>,
    pub created_at: i64,
}

impl PointsTransaction {
    #[must_use]
    pub fn new(
        amount: i32,
        kind: TransactionType,
        description: impl Into<String>,
        now: i64,
    ) -> Self {
        Self {
            id: None,
            amount,
            kind,
            description: description.into(),
            related_task_id: None,
            related_scheduled_task_id: None,
            created_at: now,
        }
    }
}
