use crate::config::RssFeedConfig;
use crate::news::NewsFetcher;
use crate::types::NewsArticle;
use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::DateTime;

pub struct RssFetcher {
    config: RssFeedConfig,
    client: reqwest::Client,
}

impl RssFetcher {
    pub fn new(config: RssFeedConfig) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (compatible; NewsBot/1.0)")
            .build()
            .unwrap();

        Self { config, client }
    }
}

#[async_trait]
impl NewsFetcher for RssFetcher {
    async fn fetch_news(&self) -> Result<Vec<NewsArticle>> {
        log::info!("Fetching RSS feed from {}", self.config.name);

        let response = self
            .client
            .get(&self.config.url)
            .send()
            .await
            .context("Failed to fetch RSS feed")?;

        let content = response
            .bytes()
            .await
            .context("Failed to read RSS feed content")?;

        let channel = rss::Channel::read_from(&content[..])
            .context("Failed to parse RSS feed")?;

        let articles: Vec<NewsArticle> = channel
            .items()
            .iter()
            .take(self.config.limit as usize)
            .filter_map(|item| {
                let title = item.title()?.to_string();
                let url = item.link()?.to_string();

                let mut article = NewsArticle::new(
                    title,
                    url,
                    self.config.name.clone(),
                );

                if let Some(description) = item.description() {
                    article = article.with_content(description.to_string());
                }

                if let Some(pub_date) = item.pub_date() {
                    if let Ok(dt) = DateTime::parse_from_rfc2822(pub_date) {
                        article = article.with_published_at(dt.with_timezone(&chrono::Utc));
                    }
                }

                Some(article)
            })
            .collect();

        log::info!(
            "Fetched {} articles from {}",
            articles.len(),
            self.config.name
        );

        Ok(articles)
    }

    fn source_name(&self) -> &str {
        &self.config.name
    }
}
