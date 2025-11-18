mod config;
mod llm;
mod news;
mod telegram;
mod types;

use anyhow::{Context, Result};
use config::Config;
use llm::{gemini::GeminiProvider, openrouter::OpenRouterProvider, LlmProvider};
use news::{reddit::RedditFetcher, techcrunch::RssFetcher, NewsFetcher};
use telegram::TelegramClient;
use types::NewsArticle;

struct NewsBot {
    config: Config,
    news_fetchers: Vec<Box<dyn NewsFetcher>>,
    llm_provider: Box<dyn LlmProvider>,
    telegram_client: TelegramClient,
}

impl NewsBot {
    fn new(config: Config) -> Result<Self> {
        // Initialize news fetchers
        let mut news_fetchers: Vec<Box<dyn NewsFetcher>> = Vec::new();

        // Add Reddit fetchers
        for reddit_config in &config.sources.reddit {
            news_fetchers.push(Box::new(RedditFetcher::new(reddit_config.clone())));
        }

        // Add RSS fetchers
        for rss_config in &config.sources.rss_feeds {
            news_fetchers.push(Box::new(RssFetcher::new(rss_config.clone())));
        }

        // Initialize LLM provider
        let llm_provider: Box<dyn LlmProvider> = match config.llm.provider.as_str() {
            "openrouter" => Box::new(OpenRouterProvider::new(
                config.llm.api_key.clone(),
                config.llm.model.clone(),
                config.llm.max_tokens,
            )),
            "gemini" => Box::new(GeminiProvider::new(
                config.llm.api_key.clone(),
                config.llm.model.clone(),
                config.llm.max_tokens,
            )),
            _ => anyhow::bail!("Unsupported LLM provider: {}", config.llm.provider),
        };

        // Initialize Telegram client
        let telegram_client = TelegramClient::new(
            config.telegram.bot_token.clone(),
            config.telegram.channel_id.clone(),
        );

        Ok(Self {
            config,
            news_fetchers,
            llm_provider,
            telegram_client,
        })
    }

    async fn fetch_all_news(&self) -> Result<Vec<NewsArticle>> {
        let mut all_articles = Vec::new();

        for fetcher in &self.news_fetchers {
            match fetcher.fetch_news().await {
                Ok(articles) => {
                    log::info!(
                        "Fetched {} articles from {}",
                        articles.len(),
                        fetcher.source_name()
                    );
                    all_articles.extend(articles);
                }
                Err(e) => {
                    log::error!(
                        "Failed to fetch news from {}: {}",
                        fetcher.source_name(),
                        e
                    );
                }
            }
        }

        log::info!("Total articles fetched: {}", all_articles.len());
        Ok(all_articles)
    }

    async fn run_once(&self) -> Result<()> {
        log::info!("Starting news fetch cycle...");

        // Fetch all news articles
        let articles = self.fetch_all_news().await?;

        if articles.is_empty() {
            log::warn!("No articles fetched, skipping summary generation");
            return Ok(());
        }

        // Generate summary using LLM
        log::info!("Generating summary for {} articles...", articles.len());
        let summary = self
            .llm_provider
            .summarize_news(&articles)
            .await
            .context("Failed to generate summary")?;

        // Send to Telegram
        log::info!("Sending summary to Telegram...");
        self.telegram_client
            .send_news_summary(&summary, articles.len())
            .await
            .context("Failed to send Telegram message")?;

        log::info!("News cycle completed successfully!");

        Ok(())
    }

    async fn run_continuous(&self) -> Result<()> {
        let interval = std::time::Duration::from_secs(
            self.config.general.check_interval_minutes * 60,
        );

        log::info!(
            "Starting continuous mode with {} minute intervals",
            self.config.general.check_interval_minutes
        );

        loop {
            if let Err(e) = self.run_once().await {
                log::error!("Error in news cycle: {}", e);
            }

            log::info!("Waiting {} minutes until next cycle...", self.config.general.check_interval_minutes);
            tokio::time::sleep(interval).await;
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    log::info!("Starting Telegram News Feed Bot...");

    // Load configuration
    let config = if std::path::Path::new("config.toml").exists() {
        log::info!("Loading configuration from config.toml");
        Config::from_file("config.toml")?
    } else {
        log::info!("Loading configuration from environment variables");
        Config::from_env()?
    };

    log::info!("Configuration loaded successfully");
    log::info!("LLM Provider: {}", config.llm.provider);
    log::info!("LLM Model: {}", config.llm.model);
    log::info!("Reddit sources: {}", config.sources.reddit.len());
    log::info!("RSS feeds: {}", config.sources.rss_feeds.len());

    // Create and run bot
    let bot = NewsBot::new(config)?;

    // Check if we should run once or continuously
    let run_mode = std::env::var("RUN_MODE").unwrap_or_else(|_| "once".to_string());

    match run_mode.as_str() {
        "continuous" => {
            log::info!("Running in continuous mode");
            bot.run_continuous().await?;
        }
        _ => {
            log::info!("Running once");
            bot.run_once().await?;
        }
    }

    Ok(())
}
