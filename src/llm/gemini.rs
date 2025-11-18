use crate::llm::LlmProvider;
use crate::types::NewsArticle;
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
    #[serde(rename = "generationConfig")]
    generation_config: GenerationConfig,
}

#[derive(Debug, Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Debug, Serialize)]
struct Part {
    text: String,
}

#[derive(Debug, Serialize)]
struct GenerationConfig {
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Vec<Candidate>,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    content: ResponseContent,
}

#[derive(Debug, Deserialize)]
struct ResponseContent {
    parts: Vec<ResponsePart>,
}

#[derive(Debug, Deserialize)]
struct ResponsePart {
    text: String,
}

pub struct GeminiProvider {
    api_key: String,
    model: String,
    max_tokens: u32,
    client: reqwest::Client,
}

impl GeminiProvider {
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
impl LlmProvider for GeminiProvider {
    async fn summarize_news(&self, articles: &[NewsArticle]) -> Result<String> {
        if articles.is_empty() {
            return Ok("No news articles to summarize.".to_string());
        }

        log::info!("Requesting summary from Gemini using model {}", self.model);

        let prompt = self.build_prompt(articles);

        let request = GeminiRequest {
            contents: vec![Content {
                parts: vec![Part { text: prompt }],
            }],
            generation_config: GenerationConfig {
                max_output_tokens: self.max_tokens,
            },
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Gemini")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Gemini API error: {}", error_text);
        }

        let gemini_response: GeminiResponse = response
            .json()
            .await
            .context("Failed to parse Gemini response")?;

        let summary = gemini_response
            .candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_else(|| "No summary generated.".to_string());

        log::info!("Successfully generated summary ({} chars)", summary.len());

        Ok(summary)
    }
}
