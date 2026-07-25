use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use thiserror::Error;

/// Erro genérico usado em toda a aplicação.
///
/// Cada variante sabe como se transformar em uma resposta HTTP adequada,
/// para que os handlers possam simplesmente usar `?` e deixar o Axum
/// cuidar do resto.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("erro de banco de dados: {0}")]
    Database(#[from] sqlx::Error),

    #[error("erro ao gerar/verificar senha: {0}")]
    Password(#[from] bcrypt::BcryptError),

    #[error("erro de autenticação (JWT): {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error("erro ao renderizar template: {0}")]
    Template(#[from] askama::Error),

    #[error("não autenticado")]
    Unauthorized,

    #[error("acesso negado a este recurso")]
    Forbidden,

    #[error("recurso não encontrado")]
    NotFound,

    #[error("dados inválidos: {0}")]
    Validation(String),
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorTemplate<'a> {
    status: u16,
    message: &'a str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Erros de autenticação redirecionam para o login, que é o
        // comportamento esperado para uma aplicação renderizada em HTML.
        if matches!(self, AppError::Unauthorized) {
            return Redirect::to("/login").into_response();
        }

        let status = match &self {
            AppError::Database(_) | AppError::Template(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Password(_) | AppError::Jwt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Validation(_) => StatusCode::BAD_REQUEST,
        };

        // Não vazamos detalhes internos (erros de banco, etc.) para o usuário final.
        let message = match &self {
            AppError::Validation(msg) => msg.clone(),
            AppError::NotFound => "O recurso solicitado não foi encontrado.".to_string(),
            AppError::Forbidden => "Você não tem permissão para acessar este recurso.".to_string(),
            _ => "Ocorreu um erro inesperado. Tente novamente mais tarde.".to_string(),
        };

        tracing::error!(error = %self, "requisição finalizada com erro");

        let template = ErrorTemplate {
            status: status.as_u16(),
            message: &message,
        };

        match template.render() {
            Ok(html) => (status, Html(html)).into_response(),
            Err(_) => (status, message).into_response(),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
