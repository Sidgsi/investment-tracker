use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use crate::auth::jwt::decode_token;
use crate::error::AppError;
use crate::AppState;

pub const AUTH_COOKIE_NAME: &str = "auth_token";

/// Extractor usado nos handlers protegidos.
///
/// Lê o cookie `auth_token`, valida o JWT nele contido e disponibiliza o id
/// da pessoa usuária autenticada. Caso o cookie esteja ausente, o token seja
/// inválido/expirado, o handler recebe `AppError::Unauthorized`, que é
/// convertido automaticamente em um redirecionamento para `/login`.
#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub user_id: Uuid,
}

#[axum::async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);

        let token = jar
            .get(AUTH_COOKIE_NAME)
            .map(|cookie| cookie.value().to_string())
            .ok_or(AppError::Unauthorized)?;

        let claims =
            decode_token(&token, &state.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;

        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

        Ok(AuthUser { user_id })
    }
}
