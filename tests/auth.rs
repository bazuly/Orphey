use orphey::models::load::AuthKind;
use orphey::models::request::RequestDraft;
use reqwest::RequestBuilder;


// draft request for tests
fn draft_with(url: &str, headers: Vec<(&str, &str)>) -> RequestDraft {
    RequestDraft {
        url: url.into(),
        headers: headers
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect(),
        ..RequestDraft::default()
    }
}

// retrieve auth header from draft test request
fn authrization(draft: &RequestDraft) -> Option<&str> {
    draft
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
        .map(|(_, value)| value.as_str())
}

#[test]
fn bearer_sets_one_auth_token() {
    let draft =
}
