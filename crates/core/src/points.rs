//! Reglas del sistema de puntos: cuánto se gana y cómo se canjean recompensas.

use rusqlite::Connection;

use crate::db::Database;
use crate::domain::{PointsTransaction, Reward, TransactionType};
use crate::error::{CoreError, CoreResult};
use crate::repository::points::PointsRepository;
use crate::repository::reward::RewardRepository;

/// Resultado de canjear una recompensa.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Purchase {
    pub transaction_id: i64,
    pub reward: Reward,
    pub balance_after: i32,
}

pub struct PointsEngine;

impl PointsEngine {
    /// Puntos que otorga un pomodoro de trabajo.
    ///
    /// Equivale a `(workMinutes * 1.5).toInt()` de la v1, con aritmética entera
    /// para evitar errores de redondeo: 25 min → 37 puntos.
    #[must_use]
    pub fn points_for_pomodoro(work_minutes: u32) -> i32 {
        (i64::from(work_minutes) * 3 / 2) as i32
    }

    /// Saldo actual del libro de puntos.
    pub fn balance(conn: &Connection) -> CoreResult<i32> {
        Ok(PointsRepository::total(conn)? as i32)
    }

    /// Registra el pomodoro completado y devuelve los puntos otorgados.
    pub fn award_pomodoro(
        conn: &Connection,
        work_minutes: u32,
        scheduled_task_id: Option<i64>,
        now: i64,
    ) -> CoreResult<i32> {
        let amount = Self::points_for_pomodoro(work_minutes);
        let mut transaction =
            PointsTransaction::new(amount, TransactionType::Earned, "Pomodoro completado", now);
        transaction.related_scheduled_task_id = scheduled_task_id;
        PointsRepository::insert(conn, &transaction)?;
        Ok(amount)
    }

    /// Canjea una recompensa: valida saldo, descuenta puntos y la desbloquea,
    /// todo en una única transacción.
    pub fn purchase_reward(db: &Database, reward_id: i64, now: i64) -> CoreResult<Purchase> {
        db.with_tx(|tx| {
            let reward = RewardRepository::get(tx, reward_id)?.ok_or(CoreError::NotFound {
                entity: "reward",
                id: reward_id,
            })?;
            if reward.is_unlocked {
                return Err(CoreError::InvalidState(format!(
                    "la recompensa «{}» ya está desbloqueada",
                    reward.name
                )));
            }

            let balance = Self::balance(tx)?;
            let cost = reward.cost_points;
            if balance < cost {
                return Err(CoreError::InsufficientPoints {
                    available: balance,
                    required: cost,
                });
            }

            let transaction = PointsTransaction::new(
                -cost,
                TransactionType::Spent,
                format!("Recompensa: {}", reward.name),
                now,
            );
            let transaction_id = PointsRepository::insert(tx, &transaction)?;
            RewardRepository::unlock(tx, reward_id, now)?;

            Ok(Purchase {
                transaction_id,
                reward,
                balance_after: balance - cost,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::RewardCategory;
    use crate::repository::points::PointsRepository;

    fn db() -> Database {
        Database::open_in_memory().expect("db")
    }

    fn add_reward(db: &Database, cost: i32) -> i64 {
        db.with_conn(|conn| {
            let reward = Reward {
                id: None,
                name: "Helado".into(),
                description: String::new(),
                category: RewardCategory::Time,
                cost_points: cost,
                icon_emoji: "🍦".into(),
                is_unlocked: false,
                purchased_at: None,
                created_at: 0,
            };
            RewardRepository::insert(conn, &reward)
        })
        .expect("reward")
    }

    #[test]
    fn pomodoro_points_match_v1() {
        assert_eq!(PointsEngine::points_for_pomodoro(25), 37);
        assert_eq!(PointsEngine::points_for_pomodoro(5), 7);
        assert_eq!(PointsEngine::points_for_pomodoro(120), 180);
    }

    #[test]
    fn purchase_fails_without_enough_points() {
        let db = db();
        let reward_id = add_reward(&db, 100);
        let result = PointsEngine::purchase_reward(&db, reward_id, 0);
        assert!(matches!(result, Err(CoreError::InsufficientPoints { .. })));
    }

    #[test]
    fn purchase_spends_points_and_unlocks() {
        let db = db();
        let reward_id = add_reward(&db, 30);
        db.with_conn(|conn| PointsEngine::award_pomodoro(conn, 25, None, 0))
            .expect("award");

        let purchase = PointsEngine::purchase_reward(&db, reward_id, 1_000).expect("purchase");
        assert_eq!(purchase.balance_after, 7);
        assert_eq!(db.with_conn(PointsRepository::total).expect("balance"), 7);

        let reward = db
            .with_conn(|conn| RewardRepository::get(conn, reward_id))
            .expect("get")
            .expect("exists");
        assert!(reward.is_unlocked);
        assert_eq!(reward.purchased_at, Some(1_000));
    }

    #[test]
    fn purchase_twice_is_rejected() {
        let db = db();
        let reward_id = add_reward(&db, 10);
        db.with_conn(|conn| PointsEngine::award_pomodoro(conn, 25, None, 0))
            .expect("award");
        PointsEngine::purchase_reward(&db, reward_id, 1).expect("first");
        let result = PointsEngine::purchase_reward(&db, reward_id, 2);
        assert!(matches!(result, Err(CoreError::InvalidState(_))));
    }
}
