use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::AppResult;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Asset {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub ticker: String,
    pub asset_type: String,
    pub quantity: f64,
    pub purchase_price: f64,
    pub current_price: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Asset {
    /// Valor atual de mercado da posição (quantidade * preço atual).
    pub fn current_value(&self) -> f64 {
        self.quantity * self.current_price
    }

    /// Valor investido originalmente (quantidade * preço de compra).
    pub fn invested_value(&self) -> f64 {
        self.quantity * self.purchase_price
    }

    /// Lucro (ou prejuízo) absoluto da posição.
    pub fn profit(&self) -> f64 {
        self.current_value() - self.invested_value()
    }

    /// Lucro (ou prejuízo) percentual da posição. Retorna 0.0 se nada foi investido.
    pub fn profit_percentage(&self) -> f64 {
        let invested = self.invested_value();
        if invested == 0.0 {
            0.0
        } else {
            (self.profit() / invested) * 100.0
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AssetForm {
    pub name: String,
    pub ticker: String,
    pub asset_type: String,
    pub quantity: f64,
    pub purchase_price: f64,
    pub current_price: f64,
}

impl Asset {
    pub async fn create(pool: &PgPool, user_id: Uuid, form: &AssetForm) -> AppResult<Asset> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            INSERT INTO assets (user_id, name, ticker, asset_type, quantity, purchase_price, current_price)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, user_id, name, ticker, asset_type, quantity, purchase_price, current_price, created_at, updated_at
            "#,
        )
        .bind(user_id)
        .bind(&form.name)
        .bind(&form.ticker)
        .bind(&form.asset_type)
        .bind(form.quantity)
        .bind(form.purchase_price)
        .bind(form.current_price)
        .fetch_one(pool)
        .await?;

        Ok(asset)
    }

    pub async fn list_for_user(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<Asset>> {
        let assets = sqlx::query_as::<_, Asset>(
            r#"
            SELECT id, user_id, name, ticker, asset_type, quantity, purchase_price, current_price, created_at, updated_at
            FROM assets
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        Ok(assets)
    }

    pub async fn find_for_user(pool: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<Option<Asset>> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            SELECT id, user_id, name, ticker, asset_type, quantity, purchase_price, current_price, created_at, updated_at
            FROM assets
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        Ok(asset)
    }

    pub async fn update(
        pool: &PgPool,
        id: Uuid,
        user_id: Uuid,
        form: &AssetForm,
    ) -> AppResult<Option<Asset>> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET name = $1,
                ticker = $2,
                asset_type = $3,
                quantity = $4,
                purchase_price = $5,
                current_price = $6,
                updated_at = now()
            WHERE id = $7 AND user_id = $8
            RETURNING id, user_id, name, ticker, asset_type, quantity, purchase_price, current_price, created_at, updated_at
            "#,
        )
        .bind(&form.name)
        .bind(&form.ticker)
        .bind(&form.asset_type)
        .bind(form.quantity)
        .bind(form.purchase_price)
        .bind(form.current_price)
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        Ok(asset)
    }

    pub async fn delete(pool: &PgPool, id: Uuid, user_id: Uuid) -> AppResult<bool> {
        let result = sqlx::query(
            r#"
            DELETE FROM assets
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Soma o valor atual de mercado de uma lista de ativos (valor total da carteira).
    pub fn total_value(assets: &[Asset]) -> f64 {
        assets.iter().map(Asset::current_value).sum()
    }

    /// Soma o lucro/prejuízo absoluto de uma lista de ativos.
    pub fn total_profit(assets: &[Asset]) -> f64 {
        assets.iter().map(Asset::profit).sum()
    }
}
