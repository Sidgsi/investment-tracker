//! Testes de integração da aplicação.
//!
//! Estes testes sobem a aplicação real (rotas + banco de dados) e simulam
//! requisições HTTP com `tower::ServiceExt::oneshot`, sem precisar de um
//! servidor rodando de verdade.
//!
//! Para executá-los é necessário ter um PostgreSQL acessível através da
//! variável de ambiente `DATABASE_URL` (o `docker-compose.yml` do projeto
//! sobe um banco compatível). O atributo `#[sqlx::test]` cuida de criar um
//! banco de dados novo e isolado para cada teste, rodando as migrations
//! automaticamente.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

use investment_tracker::config::Config;
use investment_tracker::{build_app, AppState};

const TEST_JWT_SECRET: &str = "segredo-de-teste-para-integracao";

fn test_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        config: Config {
            database_url: String::new(),
            jwt_secret: TEST_JWT_SECRET.to_string(),
            port: 0,
        },
    }
}

fn form_body(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(key, value)| format!("{key}={}", urlencoding_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Codificação simples o suficiente para os valores usados nos testes
/// (sem depender de uma crate externa de URL-encoding).
fn urlencoding_encode(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "+".to_string(),
            other => format!("%{:02X}", other as u32),
        })
        .collect()
}

fn extract_cookie(response: &axum::response::Response) -> String {
    response
        .headers()
        .get(axum::http::header::SET_COOKIE)
        .expect("resposta deveria conter um cookie de sessão")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}

#[sqlx::test]
async fn register_creates_user_and_redirects_to_dashboard(pool: PgPool) {
    let app = build_app(test_state(pool.clone()));

    let body = form_body(&[
        ("name", "Maria Silva"),
        ("email", "maria@example.com"),
        ("password", "senha123"),
        ("password_confirmation", "senha123"),
    ]);

    let request = Request::builder()
        .method("POST")
        .uri("/register")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers().get("location").unwrap(),
        "/dashboard"
    );

    let user = sqlx::query_scalar::<_, String>("SELECT email FROM users WHERE email = $1")
        .bind("maria@example.com")
        .fetch_one(&pool)
        .await
        .expect("usuário deveria ter sido criado no banco");

    assert_eq!(user, "maria@example.com");
}

#[sqlx::test]
async fn register_rejects_duplicate_email(pool: PgPool) {
    let app = build_app(test_state(pool.clone()));

    let body = form_body(&[
        ("name", "Maria Silva"),
        ("email", "duplicado@example.com"),
        ("password", "senha123"),
        ("password_confirmation", "senha123"),
    ]);

    let first_request = Request::builder()
        .method("POST")
        .uri("/register")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body.clone()))
        .unwrap();
    app.clone().oneshot(first_request).await.unwrap();

    let second_request = Request::builder()
        .method("POST")
        .uri("/register")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();
    let response = app.oneshot(second_request).await.unwrap();

    // Como o e-mail já existe, a aplicação deve re-renderizar o formulário
    // (200) com uma mensagem de erro, em vez de redirecionar.
    assert_eq!(response.status(), StatusCode::OK);

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("já está cadastrado"));
}

#[sqlx::test]
async fn login_with_wrong_password_shows_error(pool: PgPool) {
    let app = build_app(test_state(pool.clone()));

    let register_body = form_body(&[
        ("name", "Joao Souza"),
        ("email", "joao@example.com"),
        ("password", "senha-correta"),
        ("password_confirmation", "senha-correta"),
    ]);
    let register_request = Request::builder()
        .method("POST")
        .uri("/register")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(register_body))
        .unwrap();
    app.clone().oneshot(register_request).await.unwrap();

    let login_body = form_body(&[("email", "joao@example.com"), ("password", "senha-errada")]);
    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(login_body))
        .unwrap();
    let response = app.oneshot(login_request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("inválidos"));
}

#[sqlx::test]
async fn dashboard_requires_authentication(pool: PgPool) {
    let app = build_app(test_state(pool));

    let request = Request::builder()
        .uri("/dashboard")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers().get("location").unwrap(), "/login");
}

#[sqlx::test]
async fn authenticated_user_can_create_and_see_asset_in_dashboard(pool: PgPool) {
    let app = build_app(test_state(pool.clone()));

    let register_body = form_body(&[
        ("name", "Ana Paula"),
        ("email", "ana@example.com"),
        ("password", "senha123"),
        ("password_confirmation", "senha123"),
    ]);
    let register_request = Request::builder()
        .method("POST")
        .uri("/register")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(register_body))
        .unwrap();
    let register_response = app.clone().oneshot(register_request).await.unwrap();
    let cookie = extract_cookie(&register_response);

    let asset_body = form_body(&[
        ("name", "Tesouro Selic"),
        ("ticker", "selic2029"),
        ("asset_type", "Renda Fixa"),
        ("quantity", "10"),
        ("purchase_price", "100.00"),
        ("current_price", "110.50"),
    ]);
    let create_request = Request::builder()
        .method("POST")
        .uri("/assets")
        .header("content-type", "application/x-www-form-urlencoded")
        .header("cookie", cookie.clone())
        .body(Body::from(asset_body))
        .unwrap();
    let create_response = app.clone().oneshot(create_request).await.unwrap();
    assert_eq!(create_response.status(), StatusCode::SEE_OTHER);

    let dashboard_request = Request::builder()
        .uri("/dashboard")
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let dashboard_response = app.oneshot(dashboard_request).await.unwrap();
    assert_eq!(dashboard_response.status(), StatusCode::OK);

    let bytes = dashboard_response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let html = String::from_utf8(bytes.to_vec()).unwrap();

    assert!(html.contains("Tesouro Selic"));
    // O ticker é normalizado para maiúsculas ao ser salvo.
    assert!(html.contains("SELIC2029"));
    // Valor atual = 10 * 110.50 = 1105.00
    assert!(html.contains("1105.00"));
}
