use tower_http::trace::TraceLayer;

use investment_tracker::{build_app, config::Config, db, AppState};

#[tokio::main]
async fn main() {
    // Carrega variáveis do arquivo .env, se existir (não falha se não existir).
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "investment_tracker=debug,tower_http=debug".into()),
        )
        .init();

    let config = Config::from_env();

    let pool = db::init_pool(&config.database_url)
        .await
        .expect("não foi possível conectar ao banco de dados / rodar as migrations");

    tracing::info!("migrations aplicadas com sucesso");

    let port = config.port;
    let state = AppState { pool, config };

    let app = build_app(state).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("não foi possível abrir a porta TCP");

    tracing::info!("servidor rodando em http://0.0.0.0:{port}");

    axum::serve(listener, app)
        .await
        .expect("erro ao rodar o servidor");
}
