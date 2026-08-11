//! Configuration module handling user preferences, retention policies, AI providers, and TOML persistence.

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;

/// News retention cleanup threshold policy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RetentionPolicy {
    /// Keep articles for 1 hour.
    Hourly,
    /// Keep articles for 1 day (24 hours).
    Daily,
    /// Keep articles for 1 week (7 days).
    Weekly,
    /// Keep articles for 1 month (30 days).
    Monthly,
    /// Custom retention duration threshold in seconds.
    Custom(u64),
}

impl RetentionPolicy {
    /// Convert retention policy duration to seconds.
    pub fn as_seconds(&self) -> u64 {
        match self {
            RetentionPolicy::Hourly => 3600,
            RetentionPolicy::Daily => 86400,
            RetentionPolicy::Weekly => 604800,
            RetentionPolicy::Monthly => 2592000,
            RetentionPolicy::Custom(secs) => *secs,
        }
    }
}

/// TUI visual color palette theme selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    /// Classic black dark theme.
    Black,
    /// White light theme.
    White,
    /// Deep blue dark theme.
    DeepBlue,
    /// High-contrast matrix green theme.
    Matrix,
}

/// Supported AI service providers for automated news briefings and search synthesis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiProvider {
    /// Google Gemini API provider.
    Gemini,
    /// OpenAI API provider.
    OpenAi,
    /// DeepSeek API provider.
    DeepSeek,
    /// Groq API provider.
    Groq,
    /// Ollama local LLM server endpoint.
    Ollama,
}

/// Central application configuration parameters struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub retention: RetentionPolicy,
    pub fetch_interval_active_seconds: u64,
    pub fetch_interval_idle_seconds: u64,
    pub active_hours_start: u32,
    pub active_hours_end: u32,
    pub worker_threads: usize,
    pub theme: Theme,
    pub highlight_keywords: Vec<String>,
    pub ai_search_prefix: String,
    pub ai_provider: AiProvider,
    pub ai_api_key: String,
    pub ai_model: String,
    pub ai_base_url: String,
    pub weather_latitude: f64,
    pub weather_longitude: f64,
    pub ad_filter_enabled: bool,
    pub filter_keywords: Vec<String>,
}

impl Default for Config {
    /// Initialize default configuration parameters.
    fn default() -> Self {
        Config {
            retention: RetentionPolicy::Daily,
            fetch_interval_active_seconds: 60,
            fetch_interval_idle_seconds: 300,
            active_hours_start: 6,
            active_hours_end: 22,
            worker_threads: 8,
            theme: Theme::Black,
            highlight_keywords: vec![
                "Indonesia".to_string(),
                "KPK".to_string(),
                "Gempa".to_string(),
            ],
            ai_search_prefix: String::new(),
            ai_provider: AiProvider::Gemini,
            ai_api_key: String::new(),
            ai_model: String::new(),
            ai_base_url: String::new(),
            weather_latitude: -6.2088,
            weather_longitude: 106.8456,
            ad_filter_enabled: true,
            filter_keywords: vec![
                "promo".to_string(),
                "diskon".to_string(),
                "sponsored".to_string(),
                "advertorial".to_string(),
                "voucher".to_string(),
                "loker".to_string(),
                "sale".to_string(),
                "cashback".to_string(),
            ],
        }
    }
}

impl Config {
    /// Load configuration file from system config directory or initialize defaults if absent.
    pub fn load() -> Self {
        if let Some(proj_dirs) = ProjectDirs::from("", "", "LiveNewsTUI") {
            let config_dir = proj_dirs.config_dir();
            let config_path = config_dir.join("config.toml");

            if config_path.exists() {
                if let Ok(content) = fs::read_to_string(&config_path) {
                    match toml::from_str(&content) {
                        Ok(config) => return config,
                        Err(e) => {
                            log::error!(
                                "Failed to parse config TOML: {}. Backing up and resetting.",
                                e
                            );
                            let corrupt_path = config_dir.join("config.toml.corrupt");
                            let _ = fs::rename(&config_path, &corrupt_path);
                            let config = Config::default();
                            if let Ok(toml) = toml::to_string_pretty(&config) {
                                let _ = fs::write(&config_path, toml);
                            }
                            return config;
                        }
                    }
                }
            } else {
                let _ = fs::create_dir_all(config_dir);
                let config = Config::default();
                if let Ok(toml) = toml::to_string_pretty(&config) {
                    let _ = fs::write(config_path, toml);
                }
            }
        }
        Config::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        if let Some(proj_dirs) = ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
            let config_dir = proj_dirs.config_dir();
            let config_path = config_dir.join("config.toml");
            fs::create_dir_all(config_dir)?;
            let toml = toml::to_string_pretty(self)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            fs::write(config_path, toml)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retention_policy_as_seconds() {
        assert_eq!(RetentionPolicy::Hourly.as_seconds(), 3600);
        assert_eq!(RetentionPolicy::Daily.as_seconds(), 86400);
        assert_eq!(RetentionPolicy::Weekly.as_seconds(), 604800);
        assert_eq!(RetentionPolicy::Monthly.as_seconds(), 2592000);
        assert_eq!(RetentionPolicy::Custom(12345).as_seconds(), 12345);
    }
}
