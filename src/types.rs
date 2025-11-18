use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsArticle {
    pub title: String,
    pub url: String,
    pub content: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct NewsSummary {
    pub original_articles: Vec<NewsArticle>,
    pub summary: String,
    pub generated_at: DateTime<Utc>,
}

impl NewsArticle {
    pub fn new(title: String, url: String, source: String) -> Self {
        Self {
            title,
            url,
            content: None,
            published_at: None,
            source,
        }
    }

    pub fn with_content(mut self, content: String) -> Self {
        self.content = Some(content);
        self
    }

    pub fn with_published_at(mut self, published_at: DateTime<Utc>) -> Self {
        self.published_at = Some(published_at);
        self
    }
}
