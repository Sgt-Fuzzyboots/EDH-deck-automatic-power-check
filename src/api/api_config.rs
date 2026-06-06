use serde::{Deserialize, Serialize};
use super::api_info::{API_ENDPOINT, API_KEY};

#[derive(Debug, Serialize, Deserialize)]
pub struct APIConfig {
    api_endpoint: String,
    api_key: String
}

impl APIConfig {
    pub fn new() -> Self {
        APIConfig {
            api_endpoint: API_ENDPOINT.to_string(),
            api_key: API_KEY.to_string(),
        }
    }
}

impl APIConfig {
    pub fn api_endpoint(&self) -> &str {
        &self.api_endpoint
    }

    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}