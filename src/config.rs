use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RetentionPolicy {
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Custom(u64),
}

impl RetentionPolicy {
    pub fn as_seconds(&self) -> u64 {
        match self {
            RetentionPolicy::Hourly => 3600,
            RetentionPolicy::Daily => 86400,
            RetentionPolicy::Weekly => 604800,
            RetentionPolicy::Monthly => 2592000,
            RetentionPolicy::Custom(s) => *s,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Theme {
    Black,
    White,
    DeepBlue,
    Matrix,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum AiProvider {
    Gemini,
    OpenAi,
    DeepSeek,
    Groq,
    Ollama,
}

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
    pub p2p_load_sharing_enabled: bool,
    pub static_peers: Vec<String>,
}

impl Default for Config {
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
            p2p_load_sharing_enabled: true,
            static_peers: vec![],
        }
    }
}


impl Config {
    #[allow(clippy::collapsible_if)]
    pub fn load() -> Self {
        if let Some(proj_dirs) = ProjectDirs::from("com", "LiveNewsTUI", "LiveNews") {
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
