pub mod asset_routes;
pub mod auth_routes;
pub mod dashboard_routes;

use axum::routing::{get, post};
use axum::Router;

use crate::AppState;

/// Monta todas as rotas da aplicação, organizadas por responsabilidade:
/// autenticação, dashboard e ativos.
pub fn app_router(state: AppState) -> Router {
    Router::new()
        // Autenticação
        .route("/", get(auth_routes::root))
        .route(
            "/register",
            get(auth_routes::register_form).post(auth_routes::register_submit),
        )
        .route(
            "/login",
            get(auth_routes::login_form).post(auth_routes::login_submit),
        )
        .route("/logout", post(auth_routes::logout))
        // Dashboard
        .route("/dashboard", get(dashboard_routes::dashboard))
        // Ativos (CRUD)
        .route(
            "/assets",
            get(asset_routes::list_assets).post(asset_routes::create_asset),
        )
        .route("/assets/new", get(asset_routes::new_asset_form))
        .route(
            "/assets/:id/edit",
            get(asset_routes::edit_asset_form).post(asset_routes::update_asset),
        )
        .route("/assets/:id/delete", post(asset_routes::delete_asset))
        .with_state(state)
}
