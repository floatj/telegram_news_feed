# Telegram News Feed Bot

A Rust-based news aggregator bot that collects news from multiple sources, generates AI-powered summaries using LLM providers, and posts them to Telegram channels.

## Features

- **Multiple News Sources**:
  - Reddit (any subreddit)
  - RSS feeds (TechCrunch, Hacker News, The Verge, etc.)
  - Easy to extend with new sources

- **LLM Integration**:
  - OpenRouter (supports Claude, GPT-4, and other models)
  - Google Gemini (via AI Studio)
  - Configurable model selection

- **Telegram Integration**:
  - Automatic posting to Telegram channels
  - Markdown formatting support
  - Message length handling

- **Flexible Configuration**:
  - TOML configuration file
  - Environment variables support
  - Run once or continuous mode

## Prerequisites

- Rust 1.70+ (install from https://rustup.rs)
- A Telegram bot token (get from [@BotFather](https://t.me/BotFather))
- API key for OpenRouter or Google AI Studio
- A Telegram channel where your bot is an admin

## Quick Start

### 1. Get Your Credentials

**Telegram Bot:**
1. Message [@BotFather](https://t.me/BotFather) on Telegram
2. Create a new bot with `/newbot`
3. Save the bot token
4. Add your bot as an admin to your channel
5. Get your channel ID (use [@userinfobot](https://t.me/userinfobot) or format: `@channel_name`)

**LLM API Key:**
- **OpenRouter**: Sign up at https://openrouter.ai and get an API key
- **Gemini**: Get an API key from https://makersuite.google.com/app/apikey

### 2. Configure the Bot

**Option A: Using config.toml (Recommended)**

```bash
cp config.example.toml config.toml
# Edit config.toml with your credentials and preferred news sources
```

**Option B: Using Environment Variables**

```bash
cp .env.example .env
# Edit .env with your credentials
```

### 3. Build and Run

```bash
# Build the project
cargo build --release

# Run once (fetch news and post summary)
cargo run --release

# Run continuously (with interval from config)
RUN_MODE=continuous cargo run --release
```

## Configuration

### config.toml Example

```toml
[general]
check_interval_minutes = 60  # For continuous mode

[telegram]
bot_token = "123456:ABC-DEF1234ghIkl-zyx57W2v1u123ew11"
channel_id = "@yourchannel"

[llm]
provider = "openrouter"  # or "gemini"
api_key = "sk-or-v1-..."
model = "anthropic/claude-3-sonnet"  # or "gemini-pro"
max_tokens = 2000

[[sources.reddit]]
subreddit = "technology"
limit = 10

[[sources.rss_feeds]]
name = "TechCrunch"
url = "https://techcrunch.com/feed/"
limit = 10
```

### Supported Models

**OpenRouter:**
- `anthropic/claude-3-sonnet`
- `anthropic/claude-3-opus`
- `openai/gpt-4-turbo`
- `openai/gpt-3.5-turbo`
- And many more (see https://openrouter.ai/models)

**Gemini:**
- `gemini-pro`
- `gemini-1.5-pro`
- `gemini-1.5-flash`

## Usage Examples

### Run Once
```bash
cargo run --release
```

### Run Continuously
```bash
RUN_MODE=continuous cargo run --release
```

### With Custom Config File
```bash
cargo run --release -- config.custom.toml
```

### Using Environment Variables
```bash
export TELEGRAM_BOT_TOKEN="your_token"
export TELEGRAM_CHANNEL_ID="@your_channel"
export LLM_PROVIDER="gemini"
export LLM_API_KEY="your_gemini_key"
export LLM_MODEL="gemini-pro"

cargo run --release
```

## Project Structure

```
telegram_news_feed/
├── src/
│   ├── main.rs           # Entry point and orchestration
│   ├── config.rs         # Configuration management
│   ├── types.rs          # Shared data types
│   ├── news/             # News fetchers
│   │   ├── mod.rs
│   │   ├── reddit.rs     # Reddit API integration
│   │   └── techcrunch.rs # RSS feed parser
│   ├── llm/              # LLM providers
│   │   ├── mod.rs
│   │   ├── openrouter.rs # OpenRouter integration
│   │   └── gemini.rs     # Gemini API integration
│   └── telegram/         # Telegram client
│       └── mod.rs
├── Cargo.toml
├── config.example.toml
├── .env.example
└── README.md
```

## Adding New News Sources

Implement the `NewsFetcher` trait:

```rust
use async_trait::async_trait;
use crate::news::NewsFetcher;
use crate::types::NewsArticle;

pub struct MyNewsFetcher {
    // your fields
}

#[async_trait]
impl NewsFetcher for MyNewsFetcher {
    async fn fetch_news(&self) -> Result<Vec<NewsArticle>> {
        // your implementation
    }

    fn source_name(&self) -> &str {
        "MySource"
    }
}
```

## Troubleshooting

**"Failed to fetch Reddit data"**
- Reddit rate limits anonymous requests. Consider adding delays between requests.
- Check if the subreddit exists and is public.

**"Telegram API error"**
- Verify your bot token is correct
- Ensure the bot is an admin in the target channel
- Check that the channel ID format is correct (`@channel` or `-1001234567890`)

**"LLM API error"**
- Verify your API key is valid
- Check you have sufficient credits/quota
- Ensure the model name is correct for your provider

## License

MIT

## Contributing

Pull requests are welcome! For major changes, please open an issue first to discuss what you would like to change.
