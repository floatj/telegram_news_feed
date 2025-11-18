use crate::llm::LlmProvider;
use crate::types::NewsArticle;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct OpenRouterRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenRouterResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

pub struct OpenRouterProvider {
    api_key: String,
    model: String,
    max_tokens: u32,
    client: reqwest::Client,
}

impl OpenRouterProvider {
    pub fn new(api_key: String, model: String, max_tokens: u32) -> Self {
        let client = reqwest::Client::new();
        Self {
            api_key,
            model,
            max_tokens,
            client,
        }
    }

    fn build_prompt(&self, articles: &[NewsArticle]) -> String {
        let mut prompt = String::from(
            "Please provide a concise summary of the following news articles. \
            Group related topics together and highlight the most important points. \
            Format the summary in a clear, readable way suitable for a Telegram message.\n\n",
        );

        for (idx, article) in articles.iter().enumerate() {
            prompt.push_str(&format!("{}. **{}**\n", idx + 1, article.title));
            prompt.push_str(&format!("   Source: {}\n", article.source));
            prompt.push_str(&format!("   URL: {}\n", article.url));

            if let Some(content) = &article.content {
                let preview = if content.len() > 500 {
                    format!("{}...", &content[..500])
                } else {
                    content.clone()
                };
                prompt.push_str(&format!("   Content: {}\n", preview));
            }

            prompt.push('\n');
        }

        prompt.push_str("\nProvide a well-structured summary:");
        prompt
    }
}

#[async_trait]
impl LlmProvider for OpenRouterProvider {
    async fn summarize_news(&self, articles: &[NewsArticle]) -> Result<String> {
        if articles.is_empty() {
            return Ok("No news articles to summarize.".to_string());
        }

        log::info!("Requesting summary from OpenRouter using model {}", self.model);

        let prompt = self.build_prompt(articles);

        let request = OpenRouterRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt,
            }],
            max_tokens: self.max_tokens,
        };

        let response = self
            .client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request to OpenRouter")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("OpenRouter API error: {}", error_text);
        }

        let openrouter_response: OpenRouterResponse = response
            .json()
            .await
            .context("Failed to parse OpenRouter response")?;

        let summary = openrouter_response
            .choices
            .first()
            .map(|choice| choice.message.content.clone())
            .unwrap_or_else(|| "No summary generated.".to_string());

        log::info!("Successfully generated summary ({} chars)", summary.len());

        Ok(summary)
    }
}
