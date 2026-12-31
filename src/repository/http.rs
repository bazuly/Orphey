use crate::error::Error;
use crate::utils::resolve_url;
use reqwest::header::{HeaderName, HeaderValue};
use tokio::time::Instant;

use crate::models::request::{Method, RequestDraft, ResponseSnapshot};

pub async fn send(
    client: &reqwest::Client,
    draft: RequestDraft,
    base_url: &str,
) -> Result<ResponseSnapshot, Error> {
    let request = build_request(draft, base_url, &client)?;

    execute(&client, request).await
}

pub fn build_request(
    draft: RequestDraft,
    base_url: &str,
    client: &reqwest::Client,
) -> Result<reqwest::Request, Error> {
    // validate url
    let full_url = resolve_url(base_url, &draft.url)?;
    let url = reqwest::Url::parse(&full_url).map_err(|err| Error::Url(err.to_string()))?;

    let mut builder = client.request(http_method(&draft.method), url);

    for (name, value) in &draft.headers {
        if name.trim().is_empty() {
            continue;
        }

        let name =
            HeaderName::from_bytes(name.as_bytes()).map_err(|err| Error::Url(err.to_string()))?;
        let value = HeaderValue::from_str(value).map_err(|err| Error::Url(err.to_string()))?;

        builder = builder.header(name, value);
    }

    if sends_body(&draft.method) {
        builder = builder.body(draft.body);
    }

    let builder = builder.build().map_err(|err| Error::Url(err.to_string()))?;

    Ok(builder)
}

pub async fn execute(
    client: &reqwest::Client,
    request: reqwest::Request,
) -> Result<ResponseSnapshot, Error> {
    let started = Instant::now();

    let mut response = client
        .execute(request)
        .await
        .map_err(|err| Error::Network(err.to_string()))?;

    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                String::from_utf8_lossy(value.as_bytes()).into_owned(),
            )
        })
        .collect();

    let body = read_body_limited(&mut response).await?;

    Ok(ResponseSnapshot {
        status,
        headers,
        body,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

// по навзания проверяем и возвращаем нужный рест метод из reqwest
fn http_method(method: &Method) -> reqwest::Method {
    match method {
        Method::GET => reqwest::Method::GET,
        Method::POST => reqwest::Method::POST,
        Method::PATCH => reqwest::Method::PATCH,
        Method::PUT => reqwest::Method::PUT,
        Method::DELETE => reqwest::Method::DELETE,
    }
}
// если пост, пут или патч
// то прикрепляем тело к ответу
fn sends_body(method: &Method) -> bool {
    matches!(method, Method::POST | Method::PUT | Method::PATCH)
}

// в будущем перенести в конфиг
// получаем респонс чанками, если больше одного мб
// то обрезаем и записываем только самый первый чанк. (до 1 мб )
const MAX_BODY_BYTES: usize = 1024 * 1024;

async fn read_body_limited(response: &mut reqwest::Response) -> Result<String, Error> {
    let mut buffer = Vec::new();
    let mut truncated = false;

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|err| Error::Network(err.to_string()))?
    {
        let remaining = MAX_BODY_BYTES.saturating_sub(buffer.len());
        if chunk.len() > remaining {
            buffer.extend_from_slice(&chunk[..remaining]);
            truncated = true;
            break;
        }
        buffer.extend_from_slice(&chunk);
        if buffer.len() == MAX_BODY_BYTES {
            truncated = response
                .chunk()
                .await
                .map_err(|err| Error::Network(err.to_string()))?
                .is_some();
            break;
        }
    }
    let mut body = String::from_utf8_lossy(&buffer).into_owned();
    if truncated {
        body.push_str("\n\n[response truncated at 1 MB]");
    }
    Ok(body)
}
