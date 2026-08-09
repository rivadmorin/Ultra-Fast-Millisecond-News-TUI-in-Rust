use crate::db::Db;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brief {
    pub summary: String,
    pub key_threats: Vec<String>,
    pub generated_at: i64,
}

fn cache_path() -> PathBuf {
    if let Some(proj_dirs) = directories::ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
        let cache_dir = proj_dirs.cache_dir();
        let _ = fs::create_dir_all(cache_dir);
        return cache_dir.join("brief.json");
    }
    PathBuf::from("brief.json")
}

pub fn load_cached_brief() -> Option<Brief> {
    let path = cache_path();
    if let Ok(data) = fs::read_to_string(path) {
        if let Ok(brief) = serde_json::from_str::<Brief>(&data) {
            // Return if it's less than 4 hours old
            if chrono::Utc::now().timestamp() - brief.generated_at < 4 * 3600 {
                return Some(brief);
            }
        }
    }
    None
}

pub fn save_cached_brief(brief: &Brief) {
    let path = cache_path();
    if let Ok(json) = serde_json::to_string_pretty(brief) {
        let _ = fs::write(path, json);
    }
}

pub async fn generate_brief(db: Arc<Db>, config: &crate::config::Config) -> Result<Brief> {
    let items = db.get_recent_titles(20)?;
    if items.is_empty() {
        return Ok(Brief {
            summary: "No news items available to summarize.".to_string(),
            key_threats: vec!["No active threats detected".to_string()],
            generated_at: chrono::Utc::now().timestamp(),
        });
    }
    let text_to_summarize = items.join("\n");
    let prompt = format!(
        "You are a geopolitical intelligence analyst. Summarize the following recent news headlines into a clean intelligence briefing. You MUST return a JSON structure exactly matching this schema: {{\"summary\": \"a paragraph of main events\", \"key_threats\": [\"threat 1\", \"threat 2\"]}}. Do NOT wrap your response in markdown code blocks or add any other text. Here are the headlines:\n{}",
        text_to_summarize
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()?;
    let content_str = match config.ai_provider {
        crate::config::AiProvider::Gemini => {
            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
                if config.ai_model.is_empty() {
                    "gemini-1.5-flash"
                } else {
                    &config.ai_model
                },
                config.ai_api_key
            );
            let payload = serde_json::json!({
                "contents": [{
                    "parts": [{ "text": prompt }]
                }],
                "generationConfig": {
                    "responseMimeType": "application/json"
                }
            });
            let res = client
                .post(&url)
                .json(&payload)
                .send()
                .await?
                .json::<serde_json::Value>()
                .await?;
            let raw_text = res["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .unwrap_or("{}")
                .to_string();
            raw_text
        }
        _ => {
            let url = if config.ai_base_url.is_empty() {
                match config.ai_provider {
                    crate::config::AiProvider::OpenAi => {
                        "https://api.openai.com/v1/chat/completions"
                    }
                    crate::config::AiProvider::DeepSeek => {
                        "https://api.deepseek.com/v1/chat/completions"
                    }
                    crate::config::AiProvider::Groq => {
                        "https://api.groq.com/openai/v1/chat/completions"
                    }
                    _ => "http://localhost:11434/v1/chat/completions",
                }
            } else {
                &config.ai_base_url
            };
            let model = if config.ai_model.is_empty() {
                match config.ai_provider {
                    crate::config::AiProvider::OpenAi => "gpt-4o-mini",
                    crate::config::AiProvider::DeepSeek => "deepseek-chat",
                    crate::config::AiProvider::Groq => "llama-3.1-8b-instant",
                    _ => "llama3",
                }
            } else {
                &config.ai_model
            };
            let mut req = client.post(url).json(&serde_json::json!({
                "model": model,
                "messages": [{"role": "user", "content": prompt}],
                "response_format": {"type": "json_object"}
            }));
            if !config.ai_api_key.is_empty() {
                req = req.header("Authorization", format!("Bearer {}", config.ai_api_key));
            }
            let res = req.send().await?.json::<serde_json::Value>().await?;
            let raw_text = res["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("{}")
                .to_string();
            raw_text
        }
    };

    // Clean up possible markdown code block wrappers (e.g. ```json ... ```)
    let mut cleaned_str = content_str.trim();
    if cleaned_str.starts_with("```") {
        if let Some(start_idx) = cleaned_str.find('{') {
            if let Some(end_idx) = cleaned_str.rfind('}') {
                cleaned_str = &cleaned_str[start_idx..=end_idx];
            }
        }
    }

    let mut brief: Brief = serde_json::from_str(cleaned_str)?;
    brief.generated_at = chrono::Utc::now().timestamp();
    save_cached_brief(&brief);
    Ok(brief)
}
