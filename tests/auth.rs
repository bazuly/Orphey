use orphey::auth::{apply_auth, RequestAuth};
use orphey::models::load::AuthKind;
use orphey::models::request::RequestDraft;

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
    let draft = apply_auth(
        draft_with("/items", vec![]),
        &orphey::auth::RequestAuth::Bearer {
            token: "Bearer tok".into(),
        },
    );

    assert_eq!(authrization(&draft), Some("Bearer tok"));
    assert_eq!(draft.headers.len(), 1);
}

#[test]
fn empty_bearer_adds_nothing() {
    let draft = apply_auth(
        draft_with("/items", vec![]),
        &orphey::auth::RequestAuth::Bearer {
            token: "   ".into(),
        },
    );

    assert_eq!(draft.headers.len(), 0);
    assert_eq!(
        RequestAuth::Bearer {
            token: String::new()
        }
        .kind(),
        AuthKind::Bearer
    );
}
#[test]
fn existing_authorization_stays() {
    let draft = apply_auth(
        draft_with("/items", vec![("authorization", "Bearer already")]),
        &RequestAuth::Bearer {
            token: "fresh".into(),
        },
    );

    assert_eq!(authrization(&draft), Some("Bearer already"));
    assert_eq!(draft.headers.len(), 1);
}

#[test]
fn basic_encodes_username_and_password() {
    let draft = apply_auth(
        draft_with("/items", vec![]),
        &RequestAuth::Basic {
            username: " ada  ".into(),
            password: " secret ".into(),
        },
    );

    assert_eq!(authrization(&draft), Some("Basic YWRhOnNlY3JldA=="));
}

#[test]
fn empty_basic_password_adds_nothing() {
    let draft = apply_auth(
        draft_with("/items", vec![]),
        &RequestAuth::Basic {
            username: " ada  ".into(),
            password: " ".into(),
        },
    );

    assert_eq!(draft.headers.len(), 0);
}

#[test]
fn api_key_query_appends_and_skips_an_existing_key() {
    let draft = apply_auth(
        draft_with("/items", vec![]),
        &RequestAuth::ApiKey {
            key: "api key".into(),
            value: "a b".into(),
            location: orphey::auth::KeyLocation::Query,
        },
    );
    assert_eq!(draft.url, "/items?api%20key=a%20b");

    let again = apply_auth(
        draft,
        &RequestAuth::ApiKey {
            key: "api key".into(),
            value: "other".into(),
            location: orphey::auth::KeyLocation::Query,
        },
    );
    assert_eq!(again.url, "/items?api%20key=a%20b");
}
