use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::{Reward, RewardCategory};
use crate::error::CoreResult;

pub struct RewardRepository;

const COLUMNS: &str = "id, name, description, category, cost_points, icon_emoji, is_unlocked, purchased_at, created_at";

impl RewardRepository {
    pub fn list_all(conn: &Connection) -> CoreResult<Vec<Reward>> {
        Self::query(
            conn,
            &format!("SELECT {COLUMNS} FROM rewards ORDER BY cost_points ASC"),
            [],
        )
    }

    pub fn list_by_category(
        conn: &Connection,
        category: RewardCategory,
    ) -> CoreResult<Vec<Reward>> {
        Self::query(
            conn,
            &format!("SELECT {COLUMNS} FROM rewards WHERE category = ?1 ORDER BY cost_points ASC"),
            [category.as_str()],
        )
    }

    pub fn list_unlocked(conn: &Connection) -> CoreResult<Vec<Reward>> {
        Self::query(
            conn,
            &format!(
                "SELECT {COLUMNS} FROM rewards WHERE is_unlocked = 1 ORDER BY cost_points ASC"
            ),
            [],
        )
    }

    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<Reward>> {
        let sql = format!("SELECT {COLUMNS} FROM rewards WHERE id = ?1");
        Ok(conn.query_row(&sql, [id], Self::map).optional()?)
    }

    pub fn insert(conn: &Connection, reward: &Reward) -> CoreResult<i64> {
        conn.execute(
            "INSERT INTO rewards (name, description, category, cost_points, icon_emoji, \
             is_unlocked, purchased_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                &reward.name,
                &reward.description,
                reward.category.as_str(),
                reward.cost_points,
                &reward.icon_emoji,
                reward.is_unlocked,
                reward.purchased_at,
                reward.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update(conn: &Connection, reward: &Reward) -> CoreResult<()> {
        let id = reward
            .id
            .ok_or_else(|| crate::CoreError::InvalidState("la recompensa no tiene id".into()))?;
        conn.execute(
            "UPDATE rewards SET name = ?1, description = ?2, category = ?3, cost_points = ?4, \
             icon_emoji = ?5, is_unlocked = ?6, purchased_at = ?7 WHERE id = ?8",
            params![
                &reward.name,
                &reward.description,
                reward.category.as_str(),
                reward.cost_points,
                &reward.icon_emoji,
                reward.is_unlocked,
                reward.purchased_at,
                id,
            ],
        )?;
        Ok(())
    }

    pub fn delete(conn: &Connection, id: i64) -> CoreResult<bool> {
        Ok(conn.execute("DELETE FROM rewards WHERE id = ?1", [id])? > 0)
    }

    pub fn unlock(conn: &Connection, id: i64, purchased_at: i64) -> CoreResult<()> {
        conn.execute(
            "UPDATE rewards SET is_unlocked = 1, purchased_at = ?1 WHERE id = ?2",
            params![purchased_at, id],
        )?;
        Ok(())
    }

    fn query(
        conn: &Connection,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> CoreResult<Vec<Reward>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params, Self::map)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn map(row: &Row<'_>) -> rusqlite::Result<Reward> {
        let raw_category: String = row.get(3)?;
        let category = RewardCategory::parse(&raw_category).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                format!("categoría de recompensa desconocida: {raw_category}").into(),
            )
        })?;
        Ok(Reward {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            description: row.get(2)?,
            category,
            cost_points: row.get(4)?,
            icon_emoji: row.get(5)?,
            is_unlocked: row.get(6)?,
            purchased_at: row.get(7)?,
            created_at: row.get(8)?,
        })
    }
}
