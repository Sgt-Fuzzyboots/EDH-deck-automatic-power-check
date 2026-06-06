use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DeckConfig {
    deck_url: String
}

pub async fn get_deck_config() -> Result<DeckConfig, Box<dyn std::error::Error>> {
    let deck_json_input = r#"
        {
            "deck_url": "https://archidekt.com/decks/22542014/wilson_da_giant_grizzy"
        }
        "#;

    let deck_config: DeckConfig = serde_json::from_str(deck_json_input).expect("Valid JSON");
    Ok(deck_config)
}

impl DeckConfig {
    pub fn deck_url(&self) -> &str {
        &self.deck_url
    }
}