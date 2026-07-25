use askama::Template;
use axum::extract::State;
use axum::response::IntoResponse;

use crate::middleware::AuthUser;
use crate::models::{Asset, User};
use crate::render::render;
use crate::AppState;

pub struct AssetRow {
    pub id: String,
    pub name: String,
    pub ticker: String,
    pub asset_type: String,
    pub quantity: String,
    pub current_price: String,
    pub current_value: String,
    pub profit: String,
    pub profit_percentage: String,
    pub is_profit_positive: bool,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    user_name: String,
    assets: Vec<AssetRow>,
    total_value: String,
    total_invested: String,
    total_profit: String,
    is_profit_positive: bool,
    has_assets: bool,
}

pub async fn dashboard(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
) -> impl IntoResponse {
    let user = match User::find_by_id(&state.pool, user_id).await {
        Ok(Some(user)) => user,
        _ => return crate::error::AppError::Unauthorized.into_response(),
    };

    let assets = match Asset::list_for_user(&state.pool, user_id).await {
        Ok(assets) => assets,
        Err(err) => return err.into_response(),
    };

    let total_value = Asset::total_value(&assets);
    let total_invested: f64 = assets.iter().map(Asset::invested_value).sum();
    let total_profit = Asset::total_profit(&assets);

    let rows = assets
        .iter()
        .map(|asset| AssetRow {
            id: asset.id.to_string(),
            name: asset.name.clone(),
            ticker: asset.ticker.clone(),
            asset_type: asset.asset_type.clone(),
            quantity: format!("{:.4}", asset.quantity),
            current_price: format!("{:.2}", asset.current_price),
            current_value: format!("{:.2}", asset.current_value()),
            profit: format!("{:.2}", asset.profit()),
            profit_percentage: format!("{:.2}", asset.profit_percentage()),
            is_profit_positive: asset.profit() >= 0.0,
        })
        .collect::<Vec<_>>();

    let template = DashboardTemplate {
        user_name: user.name,
        has_assets: !rows.is_empty(),
        assets: rows,
        total_value: format!("{:.2}", total_value),
        total_invested: format!("{:.2}", total_invested),
        total_profit: format!("{:.2}", total_profit),
        is_profit_positive: total_profit >= 0.0,
    };

    render(template).into_response()
}
