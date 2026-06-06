use reqwest::Client;
use crate::api::ApiResponse;
use crate::api::DeckSummary;
use crate::utilities::WrappedString;


async fn wrap_deck_url_for_api(input: &str) -> WrappedString {
    WrappedString::new(input, "{\"url\":\"", "\"}")
}

pub async fn scrycheck_get_deck_data(endpoint: &str, key: &str, deck_url: &str) -> Result<DeckSummary, Box<dyn std::error::Error>> {

    let wrapped_deck_url = wrap_deck_url_for_api(deck_url).await;

    let client = Client::new();
    let res = client
        .post(endpoint)
        .bearer_auth(key)
        .header("Content-Type", "application/json")
        .body(String::from(wrapped_deck_url))
        .send()
        .await?;

    let status = res.status();
    if !status.is_success() {
        return Err(format!("ScryCheck API failure to connect to endpoint: {}", endpoint).into());
    }

    let api_response = res.text().await?;
    let deck_info_full: ApiResponse = serde_json::from_str(&api_response)?;

    if !deck_info_full.success {
        return Err(format!("ScryCheck API endpoint returned failure response: {}", api_response).into());
    }

    let deck_data: DeckSummary = deck_info_full.data.into();

    Ok(deck_data)
}