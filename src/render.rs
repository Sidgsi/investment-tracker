use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

/// Renderiza um template Askama e transforma o resultado em uma resposta HTTP.
///
/// Centralizar essa lógica aqui evita repetir o tratamento de erro de
/// renderização em cada handler.
pub fn render<T: Template>(template: T) -> Response {
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            tracing::error!(error = %err, "falha ao renderizar template");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Erro ao renderizar a página.",
            )
                .into_response()
        }
    }
}
