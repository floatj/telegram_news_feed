use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub telegram: TelegramConfig,
    pub llm: LlmConfig,
    pub sources: NewsSourcesConfig,
    #[serde(default)]
    pub general: GeneralConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub channel_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LlmConfig {
    pub provider: String, // "openrouter" or "gemini"
    pub api_key: String,
    pub model: String,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewsSourcesConfig {
    #[serde(default)]
    pub reddit: Vec<RedditSourceConfig>,
    #[serde(default)]
    pub rss_feeds: Vec<RssFeedConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RedditSourceConfig {
    pub subreddit: String,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RssFeedConfig {
    pub name: String,
    pub url: String,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeneralConfig {
    #[serde(default = "default_check_interval")]
    pub check_interval_minutes: u64,
}

fn default_limit() -> u32 {
    10
}

fn default_max_tokens() -> u32 {
    2000
}

fn default_check_interval() -> u64 {
    60
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            check_interval_minutes: default_check_interval(),
        }
    }
}

impl Config {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn from_env() -> Result<Self> {
        dotenv::dotenv().ok();

        let config = Config {
            telegram: TelegramConfig {
                bot_token: std::env::var("TELEGRAM_BOT_TOKEN")?,
                channel_id: std::env::var("TELEGRAM_CHANNEL_ID")?,
            },
            llm: LlmConfig {
                provider: std::env::var("LLM_PROVIDER").unwrap_or_else(|_| "openrouter".to_string()),
                api_key: std::env::var("LLM_API_KEY")?,
                model: std::env::var("LLM_MODEL")?,
                max_tokens: std::env::var("LLM_MAX_TOKENS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(default_max_tokens()),
            },
            sources: NewsSourcesConfig {
                reddit: vec![],
                rss_feeds: vec![],
            },
            general: GeneralConfig::default(),
        };

        Ok(config)
    }
}
