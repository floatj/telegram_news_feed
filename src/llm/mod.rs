pub mod openrouter;
pub mod gemini;

use crate::types::NewsArticle;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn summarize_news(&self, articles: &[NewsArticle]) -> Result<String>;
}
