use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tempo de vida do token de autenticação.
const TOKEN_DURATION_HOURS: i64 = 24;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject: id da pessoa usuária autenticada.
    pub sub: String,
    /// Expiration: timestamp Unix de expiração do token.
    pub exp: usize,
}

/// Gera um token JWT assinado contendo o id do usuário como "subject".
pub fn encode_token(user_id: Uuid, secret: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(TOKEN_DURATION_HOURS))
        .expect("timestamp de expiração válido")
        .timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiration,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

/// Decodifica e valida um token JWT, retornando as claims caso ele seja válido.
pub fn decode_token(token: &str, secret: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_a_valid_token() {
        let user_id = Uuid::new_v4();
        let secret = "segredo-de-teste";

        let token = encode_token(user_id, secret).unwrap();
        let claims = decode_token(&token, secret).unwrap();

        assert_eq!(claims.sub, user_id.to_string());
    }

    #[test]
    fn rejects_token_signed_with_a_different_secret() {
        let user_id = Uuid::new_v4();
        let token = encode_token(user_id, "segredo-correto").unwrap();

        let result = decode_token(&token, "segredo-errado");
        assert!(result.is_err());
    }
}
