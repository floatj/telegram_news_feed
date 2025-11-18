pub mod reddit;
pub mod techcrunch;

use crate::types::NewsArticle;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait NewsFetcher: Send + Sync {
    async fn fetch_news(&self) -> Result<Vec<NewsArticle>>;
    fn source_name(&self) -> &str;
}
