use base64::{engine::general_purpose::STANDARD, Engine};
use orphey::models::load::AuthKind;
use orphey::models::request::RequestDraft;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(tag = "scheme", rename_all = "lowercase")]
pub enum RequestAuth {
    None,
    Bearer { token: String },
    Basic { username: String, password: String },
}

impl RequestAuth {
    pub fn kind(&self) -> AuthKind {
        match self {
            RequestAuth::None => AuthKind::None,
            RequestAuth::Bearer { .. } => AuthKind::Bearer,
            RequestAuth::Basic { .. } => AuthKind::Basic,
        }
    }
}

pub fn apply_auth(mut draft: RequestDraft, auth: &RequestAuth) -> RequestDraft {
    let value = match auth {
        RequestAuth::None => return draft,
        RequestAuth::Bearer { token } => bearer_value(token),
        RequestAuth::Basic { username, password } => basic_value(username, password),
    };
    let Some(value) = value else {
        return draft;
    };
    if draft
        .headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("authorization"))
    {
        return draft;
    }
    draft.headers.push(("Authorization".into(), value));
    draft
}

fn bearer_value(token: &str) -> Option<String> {
    let token = token.trim();
    let token = token
        .strip_prefix("Bearer ")
        .or_else(|| token.strip_prefix("bearer "))
        .unwrap_or(token)
        .trim();
    if token.is_empty() {
        None
    } else {
        Some(format!("Bearer {}", token))
    }
}

fn basic_value(username: &str, password: &str) -> Option<String> {
    let username = username.trim();
    let password = password.trim();

    if username.is_empty() || password.is_empty() {
        return None;
    }
    let raw = format!("{}:{}", username, password);
    Some(format!("Basic {}", STANDARD.encode(raw.as_bytes())))
}
