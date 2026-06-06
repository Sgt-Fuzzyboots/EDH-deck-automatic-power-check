use url::Url;
use std::time::Duration;
use reqwest::{Client, StatusCode};

pub async fn validate_url_async(input: &str) -> Result<bool, String> {
    // Validate URL syntax
    let parsed = Url::parse(input).map_err(|e| format!("Invalid URL: {}{}",input , e))?;

    // Async client with timeout
    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| format!("Client build error: {}", e))?;

    // Try HEAD first
    let head_result = client.head(parsed.clone()).send().await;

    // If HEAD fails, try GET
    let response = match head_result {
        Ok(resp) => resp,
        Err(_) => client.get(parsed).send().await
            .map_err(|e| format!("Request failed: {}", e))?,
    };

    Ok(response.status().is_success() || response.status() == StatusCode::FOUND)
}