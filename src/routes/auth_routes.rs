use askama::Template;
use axum::extract::State;
use axum::response::{IntoResponse, Redirect};
use axum::Form;
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde::Deserialize;
use time::Duration as CookieDuration;

use crate::auth::{encode_token, hash_password, verify_password};
use crate::middleware::auth_middleware::AUTH_COOKIE_NAME;
use crate::models::User;
use crate::render::render;
use crate::AppState;

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterTemplate {
    error: Option<String>,
    name: String,
    email: String,
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    error: Option<String>,
    email: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterForm {
    name: String,
    email: String,
    password: String,
    password_confirmation: String,
}

/// A raiz da aplicação apenas encaminha para o dashboard; se a pessoa não
/// estiver autenticada, o próprio dashboard redireciona para o login.
pub async fn root() -> Redirect {
    Redirect::to("/dashboard")
}

pub async fn login_form() -> impl IntoResponse {
    render(LoginTemplate {
        error: None,
        email: String::new(),
    })
}

pub async fn register_form() -> impl IntoResponse {
    render(RegisterTemplate {
        error: None,
        name: String::new(),
        email: String::new(),
    })
}

pub async fn register_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<RegisterForm>,
) -> impl IntoResponse {
    let name = form.name.trim().to_string();
    let email = form.email.trim().to_lowercase();

    if let Some(error) = validate_registration(&name, &email, &form.password, &form.password_confirmation)
    {
        return render(RegisterTemplate {
            error: Some(error),
            name,
            email,
        })
        .into_response();
    }

    let password_hash = match hash_password(&form.password) {
        Ok(hash) => hash,
        Err(_) => {
            return render(RegisterTemplate {
                error: Some("Não foi possível processar a senha. Tente novamente.".to_string()),
                name,
                email,
            })
            .into_response()
        }
    };

    match User::create(&state.pool, &name, &email, &password_hash).await {
        Ok(user) => {
            let jar = login_user_cookie(jar, user.id, &state.config.jwt_secret);
            (jar, Redirect::to("/dashboard")).into_response()
        }
        Err(crate::error::AppError::Validation(message)) => render(RegisterTemplate {
            error: Some(message),
            name,
            email,
        })
        .into_response(),
        Err(_) => render(RegisterTemplate {
            error: Some("Não foi possível concluir o cadastro. Tente novamente.".to_string()),
            name,
            email,
        })
        .into_response(),
    }
}

pub async fn login_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    let email = form.email.trim().to_lowercase();
    let invalid_credentials = || LoginTemplate {
        error: Some("E-mail ou senha inválidos.".to_string()),
        email: email.clone(),
    };

    let user = match User::find_by_email(&state.pool, &email).await {
        Ok(Some(user)) => user,
        Ok(None) => return render(invalid_credentials()).into_response(),
        Err(_) => {
            return render(LoginTemplate {
                error: Some("Erro ao acessar o banco de dados. Tente novamente.".to_string()),
                email,
            })
            .into_response()
        }
    };

    let password_ok = verify_password(&form.password, &user.password_hash).unwrap_or(false);
    if !password_ok {
        return render(invalid_credentials()).into_response();
    }

    let jar = login_user_cookie(jar, user.id, &state.config.jwt_secret);
    (jar, Redirect::to("/dashboard")).into_response()
}

pub async fn logout(jar: CookieJar) -> impl IntoResponse {
    let jar = jar.remove(Cookie::from(AUTH_COOKIE_NAME));
    (jar, Redirect::to("/login"))
}

/// Gera o JWT da pessoa usuária e o coloca em um cookie HttpOnly na resposta.
fn login_user_cookie(jar: CookieJar, user_id: uuid::Uuid, secret: &str) -> CookieJar {
    // Se a geração do token falhar (praticamente nunca acontece com um
    // segredo válido), simplesmente não autenticamos a pessoa usuária.
    let token = encode_token(user_id, secret).unwrap_or_default();

    let cookie = Cookie::build((AUTH_COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .max_age(CookieDuration::hours(24))
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .build();

    jar.add(cookie)
}

fn validate_registration(
    name: &str,
    email: &str,
    password: &str,
    password_confirmation: &str,
) -> Option<String> {
    if name.is_empty() {
        return Some("Informe seu nome.".to_string());
    }

    if !email.contains('@') || !email.contains('.') {
        return Some("Informe um e-mail válido.".to_string());
    }

    if password.len() < 6 {
        return Some("A senha deve ter pelo menos 6 caracteres.".to_string());
    }

    if password != password_confirmation {
        return Some("A confirmação de senha não confere.".to_string());
    }

    None
}
