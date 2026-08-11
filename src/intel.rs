//! Intelligence module generating AI summaries, threat alerts, and automated briefings from recent news.

use crate::db::Db;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// AI Generated Intelligence Briefing payload struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brief {
    /// Concise narrative summary of key news events.
    pub summary: String,
    /// Extracted high-priority security or economic threats.
    pub key_threats: Vec<String>,
    /// Unix timestamp when briefing was generated.
    pub generated_at: i64,
}

/// Helper function to retrieve local briefing cache JSON file path.
fn cache_path() -> PathBuf {
    directories::ProjectDirs::from("", "", "LiveNewsTUI")
        .map(|proj| proj.config_dir().join("brief_cache.json"))
        .unwrap_or_else(|| PathBuf::from("brief_cache.json"))
}

/// Load cached intelligence briefing from disk if present and not expired.
pub fn load_cached_brief() -> Option<Brief> {
    let path = cache_path();
    if path.exists()
        && let Ok(content) = fs::read_to_string(path)
        && let Ok(brief) = serde_json::from_str::<Brief>(&content)
        && chrono::Utc::now().timestamp() - brief.generated_at < 4 * 3600
    {
        return Some(brief);
    }
    None
}

/// Save generated intelligence briefing payload to local JSON cache.
pub fn save_cached_brief(brief: &Brief) {
    let path = cache_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(content) = serde_json::to_string_pretty(brief) {
        let _ = fs::write(path, content);
    }
}

/// Query database articles and invoke AI provider API to generate intelligence briefing.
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

            res["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .unwrap_or("{}")
                .to_string()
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

            res["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("{}")
                .to_string()
        }
    };

    // Clean up possible markdown code block wrappers (e.g. ```json ... ```)
    let mut cleaned_str = content_str.trim();
    if cleaned_str.starts_with("```")
        && let Some(start_idx) = cleaned_str.find('{')
        && let Some(end_idx) = cleaned_str.rfind('}')
    {
        cleaned_str = &cleaned_str[start_idx..=end_idx];
    }

    let mut brief: Brief = serde_json::from_str(cleaned_str)?;
    brief.generated_at = chrono::Utc::now().timestamp();
    save_cached_brief(&brief);
    Ok(brief)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_brief_serialization() {
        let brief = Brief {
            summary: "Geopolitical summary test".to_string(),
            key_threats: vec!["Cyberattack alert".to_string()],
            generated_at: 1700000000,
        };

        let json = serde_json::to_string(&brief).unwrap();
        let parsed: Brief = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.summary, "Geopolitical summary test");
        assert_eq!(parsed.key_threats.len(), 1);
    }

    #[test]
    fn test_brief_cache_save_and_load() {
        let brief = Brief {
            summary: "Cached briefing test".to_string(),
            key_threats: vec!["Threat A".to_string()],
            generated_at: chrono::Utc::now().timestamp(),
        };

        save_cached_brief(&brief);
        let loaded = load_cached_brief();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().summary, "Cached briefing test");
    }

    #[tokio::test]
    async fn test_generate_brief_empty_db() {
        let tmp = tempdir().unwrap();
        let db = Arc::new(Db::new(tmp.path().join("empty_brief.db")).unwrap());
        let config = crate::config::Config::default();

        let brief = generate_brief(db, &config).await.unwrap();
        assert_eq!(brief.summary, "No news items available to summarize.");
        assert_eq!(brief.key_threats[0], "No active threats detected");
    }
}
