use std::{process, sync::OnceLock, time::Duration};

use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, de::DeserializeOwned};

use crate::model::login::{LoginBody, LoginResponse};

fn get_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| {
                eprintln!("No se pudo crear el cliente HTTP.");
                process::exit(1)
            })
    })
}

#[derive(Deserialize)]
struct ErrorBody {
    detail: serde_json::Value,
}

async fn error_detail(res: Response) -> Option<String> {
    let body: ErrorBody = res.json().await.ok()?;
    match body.detail {
        serde_json::Value::String(s) => Some(s),
        _ => None,
    }
}

pub async fn auth(url: &str, body: &LoginBody) -> Result<String, String> {
    let response = get_client()
        .post(format!("{url}/auth/login"))
        .json(&body)
        .send()
        .await
        .map_err(|_e| "No se pudo conectar al servidor.".to_string())?;

    let status = response.status();

    match status {
        s if s.is_success() => {
            let response: LoginResponse =
                response.json().await.map_err(|e| format!("Error: {e}"))?;
            Ok(response.access_token)
        }
        StatusCode::NOT_FOUND => Err("Usuario no existente".to_string()),
        StatusCode::FORBIDDEN => Err("Credenciales inválidas".to_string()),
        StatusCode::UNAUTHORIZED => Err("Usuario o contraseña incorrectos.".to_string()),
        StatusCode::TOO_MANY_REQUESTS => Err("Demasiados intentos. Intente más tarde.".to_string()),
        _ => Err(match error_detail(response).await {
            Some(detail) => format!("{detail} ({status})"),
            None => format!("Error del servidor ({status})"),
        }),
    }
}

pub async fn get<T: DeserializeOwned>(
    url: &str,
    endpoint: &str,
    token: String,
) -> Result<T, String> {
    Err("LOl".to_string())
}
