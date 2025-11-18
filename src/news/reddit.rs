use crate::config::RedditSourceConfig;
use crate::news::NewsFetcher;
use crate::types::NewsArticle;
use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RedditResponse {
    data: RedditData,
}

#[derive(Debug, Deserialize)]
struct RedditData {
    children: Vec<RedditChild>,
}

#[derive(Debug, Deserialize)]
struct RedditChild {
    data: RedditPost,
}

#[derive(Debug, Deserialize)]
struct RedditPost {
    title: String,
    url: String,
    selftext: Option<String>,
    created_utc: f64,
    permalink: String,
}

pub struct RedditFetcher {
    config: RedditSourceConfig,
    client: reqwest::Client,
}

impl RedditFetcher {
    pub fn new(config: RedditSourceConfig) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (compatible; NewsBot/1.0)")
            .build()
            .unwrap();

        Self { config, client }
    }
}

#[async_trait]
impl NewsFetcher for RedditFetcher {
    async fn fetch_news(&self) -> Result<Vec<NewsArticle>> {
        let url = format!(
            "https://www.reddit.com/r/{}/hot.json?limit={}",
            self.config.subreddit, self.config.limit
        );

        log::info!("Fetching Reddit posts from r/{}", self.config.subreddit);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch Reddit data")?;

        let reddit_response: RedditResponse = response
            .json()
            .await
            .context("Failed to parse Reddit response")?;

        let articles: Vec<NewsArticle> = reddit_response
            .data
            .children
            .into_iter()
            .map(|child| {
                let post = child.data;
                let published_at = DateTime::from_timestamp(post.created_utc as i64, 0)
                    .unwrap_or_else(|| Utc::now());

                let mut article = NewsArticle::new(
                    post.title,
                    format!("https://reddit.com{}", post.permalink),
                    format!("Reddit (r/{})", self.config.subreddit),
                );

                if let Some(text) = post.selftext {
                    if !text.is_empty() {
                        article = article.with_content(text);
                    }
                }

                article.with_published_at(published_at)
            })
            .collect();

        log::info!(
            "Fetched {} articles from r/{}",
            articles.len(),
            self.config.subreddit
        );

        Ok(articles)
    }

    fn source_name(&self) -> &str {
        &self.config.subreddit
    }
}
