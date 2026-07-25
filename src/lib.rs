pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod middleware;
pub mod models;
pub mod render;
pub mod routes;

use axum::Router;
use sqlx::PgPool;

use config::Config;

/// Estado compartilhado por todos os handlers da aplicação.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
}

/// Monta o `Router` completo da aplicação a partir de um estado já pronto.
///
/// Extraído em uma função própria (em vez de ficar só em `main.rs`) para que
/// os testes de integração possam montar a mesma aplicação real, apontando
/// para um banco de dados de teste.
pub fn build_app(state: AppState) -> Router {
    routes::app_router(state)
}
