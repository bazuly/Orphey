use base64::{engine::general_purpose::STANDARD, Engine};
use orphey::models::load::AuthKind;
use orphey::models::request::RequestDraft;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(tag = "scheme", rename_all = "lowercase")]
pub enum RequestAuth {
    None,
    Bearer {
        token: String,
    },
    Basic {
        username: String,
        password: String,
    },
    ApiKey {
        key: String,
        value: String,
        location: KeyLocation,
    },
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum KeyLocation {
    Header,
    Query,
}

impl RequestAuth {
    pub fn kind(&self) -> AuthKind {
        match self {
            RequestAuth::None => AuthKind::None,
            RequestAuth::Bearer { .. } => AuthKind::Bearer,
            RequestAuth::Basic { .. } => AuthKind::Basic,
            RequestAuth::ApiKey { .. } => AuthKind::ApiKey,
        }
    }
}

pub fn apply_auth(draft: RequestDraft, auth: &RequestAuth) -> RequestDraft {
    match auth {
        RequestAuth::None => draft,
        RequestAuth::Bearer { token } => push_header(draft, "Authorization", bearer_value(token)),
        RequestAuth::Basic { username, password } => {
            push_header(draft, "Authorization", basic_value(username, password))
        }

        RequestAuth::ApiKey {
            key,
            value,
            location,
        } => apply_api_key(draft, key, value, location),
    }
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

fn push_header(mut draft: RequestDraft, name: &str, value: Option<String>) -> RequestDraft {
    let Some(value) = value else {
        return draft;
    };
    if draft
        .headers
        .iter()
        .any(|(header, _)| header.eq_ignore_ascii_case(name))
    {
        return draft;
    }
    draft.headers.push((name.to_string(), value));
    draft
}

fn apply_api_key(
    mut draft: RequestDraft,
    key: &str,
    value: &str,
    location: &KeyLocation,
) -> RequestDraft {
    let key = key.trim();
    let value = value.trim();
    if key.is_empty() {
        return draft;
    };
    match location {
        KeyLocation::Header => push_header(draft, key, Some(value.to_string())),
        KeyLocation::Query => {
            if !query_has(&draft.url, key) {
                draft.url = append_query(&draft.url, key, value);
            }
            draft
        }
    }
}

fn query_has(url: &str, key: &str) -> bool {
    let Some((_, query)) = url.split_once('?') else {
        return false;
    };
    let encoded = encode_component(key);
    query.split('&').any(|pair| {
        let name = pair.split('=').next().unwrap_or("");
        name == key || name == encoded
    })
}

fn append_query(url: &str, key: &str, value: &str) -> String {
    let sep = if url.contains('?') { '&' } else { '?' };
    format!(
        "{url}{sep}{}={}",
        encode_component(key),
        encode_component(value)
    )
}

fn encode_component(raw: &str) -> String {
    let mut out = String::new();
    for byte in raw.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
