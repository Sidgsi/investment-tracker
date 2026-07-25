use askama::Template;
use axum::extract::{Path, State};
use axum::response::{IntoResponse, Redirect};
use axum::Form;
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::middleware::AuthUser;
use crate::models::asset::AssetForm;
use crate::models::Asset;
use crate::render::render;
use crate::AppState;

/// Dados recebidos do formulário HTML. Chegam como texto e são convertidos
/// (com validação) para `AssetForm`, que é o que a camada de dados espera.
#[derive(Debug, Deserialize)]
pub struct AssetInput {
    name: String,
    ticker: String,
    asset_type: String,
    quantity: String,
    purchase_price: String,
    current_price: String,
}

#[derive(Template)]
#[template(path = "asset_form.html")]
struct AssetFormTemplate {
    is_edit: bool,
    action: String,
    title: String,
    error: Option<String>,
    name: String,
    ticker: String,
    asset_type: String,
    quantity: String,
    purchase_price: String,
    current_price: String,
}

impl AssetFormTemplate {
    fn new_empty() -> Self {
        AssetFormTemplate {
            is_edit: false,
            action: "/assets".to_string(),
            title: "Cadastrar ativo".to_string(),
            error: None,
            name: String::new(),
            ticker: String::new(),
            asset_type: String::new(),
            quantity: String::new(),
            purchase_price: String::new(),
            current_price: String::new(),
        }
    }

    fn from_asset(asset: &Asset) -> Self {
        AssetFormTemplate {
            is_edit: true,
            action: format!("/assets/{}/edit", asset.id),
            title: "Editar ativo".to_string(),
            error: None,
            name: asset.name.clone(),
            ticker: asset.ticker.clone(),
            asset_type: asset.asset_type.clone(),
            quantity: asset.quantity.to_string(),
            purchase_price: asset.purchase_price.to_string(),
            current_price: asset.current_price.to_string(),
        }
    }

    fn from_input(input: &AssetInput, action: String, is_edit: bool, error: String) -> Self {
        AssetFormTemplate {
            is_edit,
            action,
            title: if is_edit {
                "Editar ativo".to_string()
            } else {
                "Cadastrar ativo".to_string()
            },
            error: Some(error),
            name: input.name.clone(),
            ticker: input.ticker.clone(),
            asset_type: input.asset_type.clone(),
            quantity: input.quantity.clone(),
            purchase_price: input.purchase_price.clone(),
            current_price: input.current_price.clone(),
        }
    }
}

pub async fn list_assets(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
) -> impl IntoResponse {
    match Asset::list_for_user(&state.pool, user_id).await {
        Ok(_) => Redirect::to("/dashboard").into_response(),
        Err(err) => err.into_response(),
    }
}

pub async fn new_asset_form() -> impl IntoResponse {
    render(AssetFormTemplate::new_empty())
}

pub async fn create_asset(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
    Form(input): Form<AssetInput>,
) -> impl IntoResponse {
    let form = match validate_asset_input(&input) {
        Ok(form) => form,
        Err(error) => {
            return render(AssetFormTemplate::from_input(
                &input,
                "/assets".to_string(),
                false,
                error,
            ))
            .into_response()
        }
    };

    match Asset::create(&state.pool, user_id, &form).await {
        Ok(_) => Redirect::to("/dashboard").into_response(),
        Err(err) => err.into_response(),
    }
}

pub async fn edit_asset_form(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match Asset::find_for_user(&state.pool, id, user_id).await {
        Ok(Some(asset)) => render(AssetFormTemplate::from_asset(&asset)).into_response(),
        Ok(None) => AppError::NotFound.into_response(),
        Err(err) => err.into_response(),
    }
}

pub async fn update_asset(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
    Path(id): Path<Uuid>,
    Form(input): Form<AssetInput>,
) -> impl IntoResponse {
    let action = format!("/assets/{}/edit", id);

    let form = match validate_asset_input(&input) {
        Ok(form) => form,
        Err(error) => {
            return render(AssetFormTemplate::from_input(&input, action, true, error))
                .into_response()
        }
    };

    match Asset::update(&state.pool, id, user_id, &form).await {
        Ok(Some(_)) => Redirect::to("/dashboard").into_response(),
        Ok(None) => AppError::NotFound.into_response(),
        Err(err) => err.into_response(),
    }
}

pub async fn delete_asset(
    State(state): State<AppState>,
    AuthUser { user_id }: AuthUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match Asset::delete(&state.pool, id, user_id).await {
        Ok(true) => Redirect::to("/dashboard").into_response(),
        Ok(false) => AppError::NotFound.into_response(),
        Err(err) => err.into_response(),
    }
}

/// Converte e valida os campos vindos do formulário HTML (texto) para os
/// tipos usados na camada de dados, retornando uma mensagem de erro amigável
/// em caso de problema.
fn validate_asset_input(input: &AssetInput) -> Result<AssetForm, String> {
    let name = input.name.trim();
    let ticker = input.ticker.trim();
    let asset_type = input.asset_type.trim();

    if name.is_empty() {
        return Err("Informe o nome do ativo.".to_string());
    }

    if ticker.is_empty() {
        return Err("Informe o ticker/código do ativo.".to_string());
    }

    if asset_type.is_empty() {
        return Err("Selecione o tipo do ativo.".to_string());
    }

    let quantity: f64 = input
        .quantity
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| "Quantidade inválida.".to_string())?;

    let purchase_price: f64 = input
        .purchase_price
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| "Preço de compra inválido.".to_string())?;

    let current_price: f64 = input
        .current_price
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| "Preço atual inválido.".to_string())?;

    if quantity <= 0.0 {
        return Err("A quantidade deve ser maior que zero.".to_string());
    }

    if purchase_price <= 0.0 || current_price <= 0.0 {
        return Err("Os preços devem ser maiores que zero.".to_string());
    }

    Ok(AssetForm {
        name: name.to_string(),
        ticker: ticker.to_uppercase(),
        asset_type: asset_type.to_string(),
        quantity,
        purchase_price,
        current_price,
    })
}
