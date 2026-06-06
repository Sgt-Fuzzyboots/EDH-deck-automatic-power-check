mod api;
mod deck_config;
mod utilities;

use crate::api::{APIConfig, get_deck_data, DeckSummary};
use crate::deck_config::{DeckConfig, get_deck_config};
use crate::utilities::validate_url_async ;

use tracing::{info, debug, error};

async fn print_deck_info(deck_subset:DeckSummary) -> Result<(), Box<dyn std::error::Error>> {
    info!("Deck name: {}", deck_subset.name);
    info!("{}", deck_subset.commander);
    info!("Power level: {} ± {}", deck_subset.power, deck_subset.power_margin);
    info!("{:#?}", deck_subset.bracket);
    info!("{:#?}", deck_subset.win_speed);
    info!("{:#?}", deck_subset.analysis_url);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let api_config: APIConfig = APIConfig::new();
    let deck_config: DeckConfig = get_deck_config().await?;
    let deck_url: &str = deck_config.deck_url();

    match validate_url_async(deck_url).await {
        Ok(true) => debug!("Deck URL okay"),
        Ok(false) => error!("TODO: Display that URL did not resolve"),
        Err(e) => error!("Deck URL Error: {}", e), //TODO: Handle error and also display deck URL error to screen
    }

    let deck_data:DeckSummary = get_deck_data(&api_config.api_endpoint(), &api_config.api_key(), deck_url).await?;
    print_deck_info(deck_data).await?;

    Ok(())
}