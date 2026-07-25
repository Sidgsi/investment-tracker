use bcrypt::{hash, verify, BcryptError, DEFAULT_COST};

/// Gera o hash de uma senha em texto puro.
pub fn hash_password(plain: &str) -> Result<String, BcryptError> {
    hash(plain, DEFAULT_COST)
}

/// Verifica se uma senha em texto puro confere com o hash armazenado.
pub fn verify_password(plain: &str, hash: &str) -> Result<bool, BcryptError> {
    verify(plain, hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_matching_password() {
        let hash = hash_password("minha-senha-secreta").unwrap();
        assert!(verify_password("minha-senha-secreta", &hash).unwrap());
    }

    #[test]
    fn verify_rejects_wrong_password() {
        let hash = hash_password("minha-senha-secreta").unwrap();
        assert!(!verify_password("senha-errada", &hash).unwrap());
    }
}
