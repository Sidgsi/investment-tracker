use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
}

impl Config {
    /// Lê a configuração a partir das variáveis de ambiente (via `.env` ou ambiente do processo).
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL precisa estar definida (veja o arquivo .env.example)");

        let jwt_secret = env::var("JWT_SECRET")
            .expect("JWT_SECRET precisa estar definida (veja o arquivo .env.example)");

        let port = env::var("PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(3000);

        Config {
            database_url,
            jwt_secret,
            port,
        }
    }
}
