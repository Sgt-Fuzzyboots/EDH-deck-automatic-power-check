use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct ApiResponse {
    pub success: bool,
    pub data: DeckData,
}

#[derive(Deserialize, Default)]
pub struct DeckData {
    #[serde(rename = "deckHash")]
    pub _deck_hash: Option<String>,
    #[serde(rename = "deckUrl")]
    pub deck_url: String,
    #[serde(rename = "sourceUrl")]
    pub _source_url: Option<String>,
    pub _source: Option<String>,
    pub name: String,
    pub commanders: Vec<String>,
    #[serde(rename = "powerLevel")]
    pub power_level: PowerLevel,
    pub bracket: Bracket,
    #[serde(rename = "winSpeed")]
    pub win_speed: WinSpeed,
    pub _vectors: Option<String>,
    pub _summary: Option<String>,
    #[serde(rename = "scoringVersion")]
    pub _scoring_version: Option<String>,
    pub _cache: Option<_CacheInfo>,
}

#[derive(Deserialize, Default)]
pub struct PowerLevel {
    pub level: f32,
    pub _display: Option<String>,
    pub _tier: Option<String>,
    pub _label: Option<String>,
    pub _description: Option<String>,
    pub _confidence: Option<String>,
    pub interval: Interval,
}

#[derive(Deserialize, Default)]
pub struct Interval {
    pub _low: Option<f32>,
    pub _high: Option<f32>,
    pub margin: f32,
    pub _label: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct Bracket {
    pub number: u32,
    pub _name: Option<String>,
    pub _description: Option<String>,
    pub _reasoning: Option<Vec<String>>,
}

#[derive(Deserialize, Default)]
pub struct WinSpeed {
    pub _earliest: Option<u32>,
    pub _typical: Option<u32>,
    #[serde(rename = "withDisruption")]
    pub _with_disruption: Option<u32>,
    pub _display: Option<String>,
    pub range: String,
}

#[derive(Deserialize, Default)]
pub struct _Vectors {
    pub velocity: Option<u32>,
    pub consistency: Option<u32>,
    pub interaction: Option<u32>,
    pub efficiency: Option<u32>,
    pub lethality: Option<u32>,
}

#[derive(Deserialize, Default)]
pub struct _Summary {
    #[serde(rename = "primaryWinCondition")]
    pub primary_win_condition: Option<_PrimaryWinCondition>,
    pub themes: Option<Vec<_Theme>>,
    pub warnings: Option<Vec<String>>,
}

#[derive(Deserialize, Default)]
pub struct _PrimaryWinCondition {
    #[serde(rename = "type")]
    pub genre: Option<String>,
    pub label: Option<String>,
    pub confidence: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct _Theme {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub genre: Option<String>,
    pub strength: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct _CacheInfo {
    pub _hit: Option<bool>,
}

pub struct DeckSummary {
    pub name: String,
    pub commander: String,
    pub power: f32,
    pub power_margin: f32,
    pub bracket: u32,
    pub win_speed: String,
    pub analysis_url: String,
}

impl From<DeckData> for DeckSummary {
    fn from(raw: DeckData) -> Self {
        Self {
            name: raw.name,
            commander: raw.commanders.join(" & "),
            power: raw.power_level.level,
            power_margin: raw.power_level.interval.margin,
            bracket: raw.bracket.number,
            win_speed: raw.win_speed.range,
            analysis_url: raw.deck_url,
        }
    }
}