use orphey::models::load::AuthKind;
use orphey::models::request::RequestDraft;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(tag = "scheme", rename_all = "lowercase")]
pub enum RequestAuth {
    None,
    Bearer { token: String },
}

impl RequestAuth {
    pub fn kind(&self) -> AuthKind {
        match self {
            RequestAuth::None => AuthKind::None,
            RequestAuth::Bearer { .. } => AuthKind::Bearer,
        }
    }
}

pub fn apply_auth(mut draft: RequestDraft, auth: &RequestAuth) -> RequestDraft {
    let RequestAuth::Bearer { token } = auth else {
        return draft;
    };
    let token = token.trim();
    let token = token
        .strip_prefix("Bearer ")
        .or_else(|| token.strip_prefix("bearer "))
        .unwrap_or(token)
        .trim();
    if token.is_empty() {
        return draft;
    }
    let has_auth = draft
        .headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("authorization"));
    if has_auth {
        return draft;
    }
    draft
        .headers
        .push(("Authorization".into(), format!("Bearer {token}")));
    draft
}
