use std::time::Duration;

use crate::error::Error;

pub fn now_ms() -> u64 {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    ms
}

pub fn create_client() -> Result<reqwest::Client, Error> {
    // создаем клиента для http запроса
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|err| Error::Network(err.to_string()))?;

    Ok(client)
}

// https://jsonplaceholder.typicode.com/posts/1

pub fn resolve_url(base: &str, path: &str) -> Result<String, Error> {
    let path = path.trim();

    if path.is_empty() {
        return Err(Error::Url("Url is empty!".into()));
    }

    if path.contains("://") {
        return Ok(path.to_string());
    }

    let base = base.trim().trim_end_matches("/");

    if base.is_empty() {
        return Err(Error::Url("Base url is empty!".into()));
    }

    let suffix = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };

    let url = format!("{base}{suffix}");
    Ok(url)
}

#[test]
fn join_base_and_pat() {
    let url = resolve_url("  https://api.example.com/  ", " /items ").unwrap();
    let expected_url = "https://api.example.com/items";
    assert_eq!(url, expected_url);
}

#[test]
fn add_slash_when_the_path_has_none() {
    let url = resolve_url("  https://api.example.com/  ", " items ").unwrap();
    let expected_url = "https://api.example.com/items";
    assert_eq!(url, expected_url);
}

#[test]
fn absolute_url_ignore_the_base() {
    let url = resolve_url(" ", "https://api.example.com/items").unwrap();
    let expected_url = "https://api.example.com/items";
    assert_eq!(url, expected_url);
}

#[test]
fn empty_path_is_an_error() {
    let err_url = resolve_url("https://api.example.com/", "  ").unwrap_err();
    assert_eq!(err_url.to_string(), "Url is empty!");
}

#[test]
fn empty_base_is_an_error() {
    let err_url = resolve_url("  /", "/items").unwrap_err();
    assert_eq!(err_url.to_string(), "Base url is empty!")
}
