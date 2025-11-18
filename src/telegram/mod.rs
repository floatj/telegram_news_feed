use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct SendMessageRequest {
    chat_id: String,
    text: String,
    parse_mode: String,
}

#[derive(Debug, Deserialize)]
struct TelegramResponse {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

pub struct TelegramClient {
    bot_token: String,
    channel_id: String,
    client: reqwest::Client,
}

impl TelegramClient {
    pub fn new(bot_token: String, channel_id: String) -> Self {
        let client = reqwest::Client::new();
        Self {
            bot_token,
            channel_id,
            client,
        }
    }

    pub async fn send_message(&self, text: &str) -> Result<()> {
        log::info!("Sending message to Telegram channel {}", self.channel_id);

        let url = format!(
            "https://api.telegram.org/bot{}/sendMessage",
            self.bot_token
        );

        let request = SendMessageRequest {
            chat_id: self.channel_id.clone(),
            text: text.to_string(),
            parse_mode: "Markdown".to_string(),
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .context("Failed to send Telegram message")?;

        let telegram_response: TelegramResponse = response
            .json()
            .await
            .context("Failed to parse Telegram response")?;

        if !telegram_response.ok {
            let error = telegram_response
                .description
                .unwrap_or_else(|| "Unknown error".to_string());
            anyhow::bail!("Telegram API error: {}", error);
        }

        log::info!("Successfully sent message to Telegram");

        Ok(())
    }

    pub async fn send_news_summary(&self, summary: &str, article_count: usize) -> Result<()> {
        let header = format!(
            "📰 *News Summary* - {} articles\n\n",
            article_count
        );

        let footer = format!(
            "\n\n_Generated at: {}_",
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        );

        let full_message = format!("{}{}{}", header, summary, footer);

        // Telegram has a 4096 character limit for messages
        let message = if full_message.len() > 4096 {
            log::warn!(
                "Message too long ({} chars), truncating to 4096",
                full_message.len()
            );
            format!("{}...", &full_message[..4090])
        } else {
            full_message
        };

        self.send_message(&message).await
    }
}
