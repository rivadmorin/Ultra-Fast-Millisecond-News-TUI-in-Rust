//! Application state module managing TUI view modes, events, user navigation, and settings.

use crate::config::{Config, Theme};
use crate::db::{Db, NewsItem};
use crate::sources::get_categories;
use chrono::TimeZone;
use std::borrow::Cow;
use std::sync::Arc;

/// Event enum dispatched to the main TUI event loop.
pub enum AppEvent {
    /// Periodic tick event for UI redrawing and background polling.
    Tick,
    /// Terminal keyboard input event.
    Input(crossterm::event::KeyEvent),
    /// Asynchronous database query result containing retrieved news items.
    DbResult {
        category: String,
        search: String,
        show_highlights_only: bool,
        items: Vec<NewsItem>,
    },
    /// Asynchronous AI briefing generation result.
    BriefResult(crate::intel::Brief),
    /// Asynchronous weather update result.
    WeatherResult(crate::weather::WeatherData),
}

/// Active user interface view mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    /// Main split dashboard view showing news list and live updates.
    Main,
    /// Detailed reading mode for a selected article.
    Reading,
    /// System configuration and settings management panel.
    Settings,
    /// High-level AI summary and intelligence briefing view.
    Brief,
    /// Network diagnostics and system insights dashboard.
    Insights,
    /// Boss screen mode masking TUI with fake system terminal log output.
    #[allow(dead_code)]
    BossScreen,
}

/// Interactive settings configuration fields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsField {
    /// Custom prompt prefix prepended to AI search queries.
    AiSearchPrefix,
    /// Active hours fetch interval in seconds.
    FetchIntervalActive,
    /// Idle hours fetch interval in seconds.
    FetchIntervalIdle,
    /// Active hours window start time (0-23 hour).
    ActiveHoursStart,
    /// Active hours window end time (0-23 hour).
    ActiveHoursEnd,
    /// Visual color palette theme selector.
    Theme,
    /// Manual database retention cleanup action.
    DatabaseCleanup,
    /// Database vacuum and space compaction action.
    DatabaseVacuum,
    /// Full database reset and news wipe action.
    DatabaseClear,
    /// Add Google Alert RSS feed URL input.
    AddGoogleAlert,
    /// Add custom feed URL.
    AddCustomFeedUrl,
    /// Add custom feed name.
    AddCustomFeedName,
    /// Add custom feed category.
    AddCustomFeedCat,
    /// Delete selected custom source.
    DeleteCustomSource,
    /// Selected AI provider dropdown.
    AiProvider,
    /// AI provider API key input field.
    AiApiKey,
    /// AI model name configuration.
    AiModel,
    /// AI provider base URL endpoint.
    AiBaseUrl,
    /// Weather latitude location coordinate.
    WeatherLatitude,
    /// Weather longitude location coordinate.
    WeatherLongitude,
    /// Toggle advertisement filter engine.
    AdFilterEnabled,
    /// Highlight keywords list field.
    Keywords,
    /// Filter/Ad keywords list field.
    FilterKeywords,
}

/// Aggregated system diagnostics and network metrics dataset.
#[derive(Debug, Clone, Default)]
pub struct InsightsData {
    /// Most frequent keywords extracted across database articles.
    pub top_keywords: Vec<(String, usize)>,
    /// Top news sources by total ingested article count.
    pub top_sources: Vec<(String, usize)>,
    /// Distribution count of articles grouped by news category.
    pub category_counts: Vec<(String, usize)>,
    /// Feed health statistics (healthy feeds count, total feeds count).
    pub feed_health: (usize, usize),
    /// Ingestion rate metrics (articles per hour rate, 24h total count).
    pub ingestion_rate: (f64, usize),
    /// Current SQLite news database size in bytes.
    pub db_size_bytes: u64,
    /// Local machine IP address.
    pub local_ip: String,
    /// Active network interface type.
    pub network_type: String,
    /// Average HTTP fetch latency in milliseconds.
    pub average_latency_ms: u64,
}

/// Core application state container for the TUI interface.
pub struct App {
    pub db: Arc<Db>,
    pub config: Config,
    pub categories: Vec<&'static str>,
    pub selected_category: usize,
    pub selected_item: usize,
    pub items: Vec<NewsItem>,
    pub stats: (usize, usize),
    pub should_quit: bool,
    pub view_mode: ViewMode,
    pub is_searching: bool,
    pub is_showing_help: bool,
    pub search_query: String,
    pub refresh_countdown: i64,
    last_db_change: u64,
    last_search_query: String,
    last_is_searching: bool,
    last_selected_category: usize,
    pub settings_selected_field: SettingsField,
    pub settings_edit_mode: bool,
    pub settings_edit_buffer: String,
    pub settings_selected_keyword_idx: usize,
    pub settings_selected_filter_keyword_idx: usize,
    pub category_counts: std::collections::HashMap<Cow<'static, str>, usize>,
    pub total_sources: usize,
    pub insights_data: Option<InsightsData>,
    pub reading_scroll: u16,
    pub show_highlights_only: bool,
    pub boss_mode: bool,
    pub custom_sources_list: Vec<(String, String, String)>,
    pub selected_custom_source_idx: usize,
    pub settings_error_msg: Option<String>,
    pub settings_success_msg: Option<String>,
    pub settings_confirm_clear_db: bool,
    pub cached_selected_category: usize,
    pub cached_search_query: String,
    pub cached_show_highlights_only: bool,
    pub custom_feed_url: String,
    pub custom_feed_name: String,
    pub custom_feed_cat: String,
    pub highlight_unread_counts: std::collections::HashMap<String, usize>,
    pub event_tx: Option<tokio::sync::mpsc::UnboundedSender<AppEvent>>,
    pub category_cache: std::collections::HashMap<String, Vec<NewsItem>>,
    pub ai_brief: Option<crate::intel::Brief>,
    pub weather_data: Option<crate::weather::WeatherData>,
}

impl App {
    /// Construct a new App instance with initial database connection pool and config state.
    pub fn new(db: Arc<Db>, config: Config) -> Self {
        let categories = get_categories();
        let sources = crate::sources::get_sources();
        let total_sources = sources.len();
        let mut category_counts = std::collections::HashMap::new();
        for s in &sources {
            *category_counts.entry(s.category.clone()).or_insert(0) += 1;
        }

        let highlight_unread_counts = db
            .get_highlight_unread_counts(&config.highlight_keywords)
            .unwrap_or_default();

        let mut app = App {
            db,
            config,
            categories,
            selected_category: 0,
            selected_item: 0,
            items: Vec::new(),
            stats: (0, 0),
            should_quit: false,
            view_mode: ViewMode::Main,
            is_searching: false,
            is_showing_help: false,
            search_query: String::new(),
            refresh_countdown: 0,
            last_db_change: 0,
            last_search_query: String::new(),
            last_is_searching: false,
            last_selected_category: 0,
            settings_selected_field: SettingsField::Keywords,
            settings_edit_mode: false,
            settings_edit_buffer: String::new(),
            settings_selected_keyword_idx: 0,
            settings_selected_filter_keyword_idx: 0,
            category_counts,
            total_sources,
            insights_data: None,
            reading_scroll: 0,
            show_highlights_only: false,
            boss_mode: false,
            custom_sources_list: Vec::new(),
            selected_custom_source_idx: 0,
            settings_error_msg: None,
            settings_success_msg: None,
            settings_confirm_clear_db: false,
            cached_selected_category: 9999,
            cached_search_query: String::new(),
            cached_show_highlights_only: false,
            custom_feed_url: String::new(),
            custom_feed_name: String::new(),
            custom_feed_cat: String::new(),
            highlight_unread_counts,
            event_tx: None,
            category_cache: std::collections::HashMap::new(),
            ai_brief: None,
            weather_data: None,
        };
        app.load_insights_data();
        app
    }
}

/// Retrieve local machine IP address string.
fn get_local_ip() -> String {
    if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0")
        && socket.connect("8.8.8.8:80").is_ok()
        && let Ok(local_addr) = socket.local_addr()
    {
        return local_addr.ip().to_string();
    }
    "127.0.0.1".to_string()
}

/// Determine network type classification based on IP address string.
fn get_network_type(ip: &str) -> String {
    if ip == "127.0.0.1" {
        "Loopback/Offline".to_string()
    } else if ip.starts_with("192.168.") || ip.starts_with("10.") || ip.starts_with("172.16.") {
        "LAN/WiFi (Private)".to_string()
    } else {
        "WAN/Cellular (Public)".to_string()
    }
}

impl App {
    /// Populate InsightsData diagnostics metrics from SQLite database queries.
    pub fn load_insights_data(&mut self) {
        let titles = self.db.get_recent_titles(2000).unwrap_or_default();
        let cat_counts = self.db.get_category_counts().unwrap_or_default();
        let sources = self.db.get_top_sources(5).unwrap_or_default();
        let health = self.db.get_feed_health_stats().unwrap_or_default();
        let rate = self.db.get_ingestion_rate_stats().unwrap_or_default();

        let stopwords: std::collections::HashSet<&str> = [
            "dan", "di", "yang", "ke", "dari", "untuk", "dalam", "pada", "dengan", "adalah",
            "itu", "ini", "sebagai", "bagi", "akan", "oleh", "atau", "juga", "dapat", "ia",
            "kami", "mereka", "kita", "kamu", "saya", "dia", "tentang", "serta", "tersebut",
            "telah", "bisa", "ada", "berita", "kota", "hari", "terkait", "banyak", "menurut",
            "the", "to", "and", "a", "of", "in", "for", "on", "is", "at", "by", "an", "with",
            "from", "as", "about", "that", "this", "it", "are", "be", "was", "were", "or",
            "new", "us", "uk", "not", "but", "with", "after", "before", "news", "top",
            "latest", "how", "why", "who", "what", "where", "when", "which",
        ]
        .iter()
        .cloned()
        .collect();

        let mut word_counts = std::collections::HashMap::new();
        for title in &titles {
            for word in title.split_whitespace() {
                let cleaned: String = word
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
                    .to_lowercase();
                // Exclude purely numeric tokens (like "2026")
                let is_numeric = !cleaned.is_empty() && cleaned.chars().all(|c| c.is_numeric());
                if cleaned.len() > 2 && !stopwords.contains(cleaned.as_str()) && !is_numeric {
                    *word_counts.entry(cleaned).or_insert(0) += 1;
                }
            }
        }
        let mut top_keywords: Vec<(String, usize)> = word_counts.into_iter().collect();
        top_keywords.sort_by_key(|b| std::cmp::Reverse(b.1));
        top_keywords.truncate(10);

        let db_size_bytes = self.db.get_db_size().unwrap_or(0);

        // Network Diagnostics
        let local_ip = get_local_ip();
        let network_type = get_network_type(&local_ip);
        let average_latency_ms = self.db.get_average_latency().unwrap_or(0);

        self.insights_data = Some(InsightsData {
            top_keywords,
            top_sources: sources,
            category_counts: cat_counts,
            feed_health: health,
            ingestion_rate: rate,
            db_size_bytes,
            local_ip,
            network_type,
            average_latency_ms,
        });
    }

    /// Asynchronously fetch weather data from Open-Meteo REST API.
    pub fn fetch_weather_async(&mut self) {
        if let Some(tx) = &self.event_tx {
            let tx_clone = tx.clone();
            let lat = self.config.weather_latitude;
            let lon = self.config.weather_longitude;
            tokio::spawn(async move {
                if let Ok(w) = crate::weather::fetch_weather(lat, lon).await {
                    let _ = tx_clone.send(AppEvent::WeatherResult(w));
                }
            });
        }
    }

    /// Asynchronously generate AI intelligence briefing from recent articles.
    pub fn fetch_brief_async(&mut self) {
        if let Some(tx) = &self.event_tx {
            let tx_clone = tx.clone();
            let db = Arc::clone(&self.db);
            let config = self.config.clone();
            tokio::spawn(async move {
                if let Ok(b) = crate::intel::generate_brief(db, &config).await {
                    let _ = tx_clone.send(AppEvent::BriefResult(b));
                }
            });
        }
    }

    /// Retrieve news items from SQLite database matching current category and search filter.
    fn fetch_items_from_db(&mut self) {
        let current_change = self.db.get_change_count();
        if self.last_db_change == current_change
            && self.cached_selected_category == self.selected_category
            && self.cached_search_query == self.search_query
            && self.cached_show_highlights_only == self.show_highlights_only
        {
            // Cache Hit: Bypass SQLite query entirely!
            return;
        }

        // Cache Miss: Update memoization keys
        self.last_db_change = current_change;
        self.cached_selected_category = self.selected_category;
        self.cached_search_query = self.search_query.clone();
        self.cached_show_highlights_only = self.show_highlights_only;

        let cat = if self.categories[self.selected_category] == "All" {
            None
        } else {
            Some(self.categories[self.selected_category].to_string())
        };

        let search = if self.search_query.is_empty() {
            None
        } else {
            Some(self.search_query.clone())
        };

        let highlight_kws = if self.show_highlights_only {
            Some(self.config.highlight_keywords.clone())
        } else {
            None
        };

        // Cache key for non-search views
        let cache_key = if search.is_none() {
            Some(format!(
                "{}:{}",
                self.categories[self.selected_category], self.show_highlights_only
            ))
        } else {
            None
        };

        if let Some(ref key) = cache_key
            && let Some(cached_items) = self.category_cache.get(key)
        {
            self.items = cached_items.clone();
            if self.items.is_empty() {
                self.selected_item = 0;
            } else if self.selected_item >= self.items.len() {
                self.selected_item = self.items.len() - 1;
            }
            return; // Return immediately from memory cache!
        }

        // If not in cache, fetch asynchronously using spawn_blocking
        if let Some(ref tx) = self.event_tx {
            let db = Arc::clone(&self.db);
            let tx_clone = tx.clone();
            let req_category = self.categories[self.selected_category].to_string();
            let req_search = self.search_query.clone();
            let req_highlights = self.show_highlights_only;

            tokio::spawn(async move {
                let res = tokio::task::spawn_blocking(move || {
                    db.get_latest_items(
                        200,
                        cat.as_deref(),
                        search.as_deref(),
                        highlight_kws.as_deref(),
                    )
                })
                .await;

                if let Ok(Ok(items)) = res {
                    let _ = tx_clone.send(AppEvent::DbResult {
                        category: req_category,
                        search: req_search,
                        show_highlights_only: req_highlights,
                        items,
                    });
                }
            });
        } else {
            // Fallback for startup when event_tx is not set yet
            if let Ok(new_items) = self.db.get_latest_items(
                200,
                cat.as_deref(),
                search.as_deref(),
                highlight_kws.as_deref(),
            ) {
                if let Some(ref key) = cache_key {
                    self.category_cache.insert(key.clone(), new_items.clone());
                }
                self.items = new_items;
                if self.items.is_empty() {
                    self.selected_item = 0;
                } else if self.selected_item >= self.items.len() {
                    self.selected_item = self.items.len() - 1;
                }
            }
        }
    }

    /// Handle incoming database query result payload and update article list.
    pub fn on_db_result(
        &mut self,
        res_category: String,
        res_search: String,
        res_highlights: bool,
        items: Vec<NewsItem>,
    ) {
        // Cache the items under its exact category if not in search mode
        if res_search.is_empty() {
            let key = format!("{}:{}", res_category, res_highlights);
            self.category_cache.insert(key, items.clone());
        }

        // Only update current UI items if the response matches current active view filters!
        let current_category = self.categories[self.selected_category];
        if res_category == current_category
            && res_search == self.search_query
            && res_highlights == self.show_highlights_only
        {
            self.items = items;
            if self.items.is_empty() {
                self.selected_item = 0;
            } else if self.selected_item >= self.items.len() {
                self.selected_item = self.items.len() - 1;
            }
        }
    }

    /// Refresh unread count statistics for configured highlight keywords.
    pub fn update_highlight_counts(&mut self) {
        if let Ok(counts) = self
            .db
            .get_highlight_unread_counts(&self.config.highlight_keywords)
        {
            self.highlight_unread_counts = counts;
        }
    }

    /// Process keyboard input in Settings mode for navigation and editing.
    #[allow(clippy::collapsible_if)]
    pub fn handle_settings_input(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        if self.settings_edit_mode {
            match key.code {
                KeyCode::Enter => {
                    self.settings_edit_mode = false;
                    self.settings_error_msg = None;
                    match self.settings_selected_field {
                        SettingsField::Keywords => {
                            if self.settings_selected_keyword_idx
                                < self.config.highlight_keywords.len()
                            {
                                if self.settings_edit_buffer.is_empty() {
                                    self.config
                                        .highlight_keywords
                                        .remove(self.settings_selected_keyword_idx);
                                    if self.settings_selected_keyword_idx
                                        >= self.config.highlight_keywords.len()
                                        && self.settings_selected_keyword_idx > 0
                                    {
                                        self.settings_selected_keyword_idx -= 1;
                                    }
                                } else {
                                    self.config.highlight_keywords
                                        [self.settings_selected_keyword_idx] =
                                        self.settings_edit_buffer.clone();
                                }
                            } else {
                                if !self.settings_edit_buffer.is_empty() {
                                    self.config
                                        .highlight_keywords
                                        .push(self.settings_edit_buffer.clone());
                                    self.settings_selected_keyword_idx =
                                        self.config.highlight_keywords.len() - 1;
                                }
                            }
                            let _ = self.config.save();
                        }
                        SettingsField::FilterKeywords => {
                            if self.settings_selected_filter_keyword_idx
                                < self.config.filter_keywords.len()
                            {
                                if self.settings_edit_buffer.is_empty() {
                                    self.config
                                        .filter_keywords
                                        .remove(self.settings_selected_filter_keyword_idx);
                                    if self.settings_selected_filter_keyword_idx
                                        >= self.config.filter_keywords.len()
                                        && self.settings_selected_filter_keyword_idx > 0
                                    {
                                        self.settings_selected_filter_keyword_idx -= 1;
                                    }
                                } else {
                                    self.config.filter_keywords
                                        [self.settings_selected_filter_keyword_idx] =
                                        self.settings_edit_buffer.clone();
                                }
                            } else {
                                if !self.settings_edit_buffer.is_empty() {
                                    self.config
                                        .filter_keywords
                                        .push(self.settings_edit_buffer.clone());
                                    self.settings_selected_filter_keyword_idx =
                                        self.config.filter_keywords.len() - 1;
                                }
                            }
                            let _ = self.config.save();
                        }
                        SettingsField::AiSearchPrefix => {
                            self.config.ai_search_prefix = self.settings_edit_buffer.clone();
                            let _ = self.config.save();
                        }
                        SettingsField::FetchIntervalActive => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u64>() {
                                self.config.fetch_interval_active_seconds = val;
                                let _ = self.config.save();
                            }
                        }
                        SettingsField::FetchIntervalIdle => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u64>() {
                                self.config.fetch_interval_idle_seconds = val;
                                let _ = self.config.save();
                            }
                        }
                        SettingsField::ActiveHoursStart => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u32>() {
                                if val < 24 {
                                    self.config.active_hours_start = val;
                                    let _ = self.config.save();
                                }
                            }
                        }
                        SettingsField::ActiveHoursEnd => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u32>() {
                                if val < 24 {
                                    self.config.active_hours_end = val;
                                    let _ = self.config.save();
                                }
                            }
                        }
                        SettingsField::AddGoogleAlert => {
                            let keyword = self.settings_edit_buffer.trim().to_string();
                            if keyword.is_empty() {
                                self.settings_error_msg = Some(
                                    "Error: Keyword cannot be empty! Example: 'mutasi polri'"
                                        .to_string(),
                                );
                                self.settings_edit_mode = true;
                            } else {
                                let encoded = url_encode(&keyword);
                                let url = format!(
                                    "https://news.google.com/rss/search?q={}&hl=id&gl=ID&ceid=ID:id",
                                    encoded
                                );
                                let category = if self.categories[self.selected_category] == "All" {
                                    "Indonesia"
                                } else {
                                    self.categories[self.selected_category]
                                };
                                let name = format!("Google Alert - {}", keyword);
                                if let Err(e) = self.db.insert_custom_source(&url, category, &name)
                                {
                                    self.settings_error_msg =
                                        Some(format!("Error: Failed to save to DB: {}", e));
                                    self.settings_edit_mode = true;
                                } else {
                                    self.custom_sources_list =
                                        self.db.get_custom_sources().unwrap_or_default();
                                    self.selected_custom_source_idx = 0;
                                }
                            }
                        }
                        SettingsField::AddCustomFeedUrl => {
                            let url = self.settings_edit_buffer.trim().to_string();
                            if let Ok(parsed) = reqwest::Url::parse(&url) {
                                if parsed.scheme() == "http" || parsed.scheme() == "https" {
                                    self.custom_feed_url = url;
                                } else {
                                    self.settings_error_msg = Some("Error: URL must start with http/https! Example: 'https://domain.com/feed.xml'".to_string());
                                    self.settings_edit_mode = true;
                                }
                            } else {
                                self.settings_error_msg = Some("Error: Invalid URL format! Example: 'https://domain.com/feed.xml'".to_string());
                                self.settings_edit_mode = true;
                            }
                        }
                        SettingsField::AddCustomFeedName => {
                            let name = self.settings_edit_buffer.trim().to_string();
                            if name.is_empty() {
                                self.settings_error_msg = Some(
                                    "Error: Name cannot be empty! Example: 'Rust Blog'".to_string(),
                                );
                                self.settings_edit_mode = true;
                            } else {
                                self.custom_feed_name = name;
                            }
                        }
                        SettingsField::AddCustomFeedCat => {
                            let cat = self.settings_edit_buffer.trim().to_string();
                            if cat.is_empty() {
                                self.settings_error_msg = Some(
                                    "Error: Category cannot be empty! Example: 'Tech'".to_string(),
                                );
                                self.settings_edit_mode = true;
                            } else if self.custom_feed_url.is_empty()
                                || self.custom_feed_name.is_empty()
                            {
                                self.settings_error_msg = Some(
                                    "Error: Please fill URL and Name fields first!".to_string(),
                                );
                            } else {
                                self.custom_feed_cat = cat;
                                if let Err(e) = self.db.insert_custom_source(
                                    &self.custom_feed_url,
                                    &self.custom_feed_cat,
                                    &self.custom_feed_name,
                                ) {
                                    self.settings_error_msg =
                                        Some(format!("Error: Failed to save to DB: {}", e));
                                    self.settings_edit_mode = true;
                                } else {
                                    self.custom_feed_url.clear();
                                    self.custom_feed_name.clear();
                                    self.custom_feed_cat.clear();
                                    self.custom_sources_list =
                                        self.db.get_custom_sources().unwrap_or_default();
                                    self.selected_custom_source_idx = 0;
                                }
                            }
                        }
                        SettingsField::AiApiKey => {
                            self.config.ai_api_key = self.settings_edit_buffer.trim().to_string();
                            let _ = self.config.save();
                        }
                        SettingsField::AiModel => {
                            self.config.ai_model = self.settings_edit_buffer.trim().to_string();
                            let _ = self.config.save();
                        }
                        SettingsField::AiBaseUrl => {
                            self.config.ai_base_url = self.settings_edit_buffer.trim().to_string();
                            let _ = self.config.save();
                        }
                        SettingsField::WeatherLatitude => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<f64>() {
                                if (-90.0..=90.0).contains(&val) {
                                    self.config.weather_latitude = val;
                                    let _ = self.config.save();
                                } else {
                                    self.settings_error_msg = Some(
                                        "Error: Latitude must be between -90 and 90!".to_string(),
                                    );
                                    self.settings_edit_mode = true;
                                }
                            } else {
                                self.settings_error_msg =
                                    Some("Error: Invalid float value!".to_string());
                                self.settings_edit_mode = true;
                            }
                        }
                        SettingsField::WeatherLongitude => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<f64>() {
                                if (-180.0..=180.0).contains(&val) {
                                    self.config.weather_longitude = val;
                                    let _ = self.config.save();
                                } else {
                                    self.settings_error_msg = Some(
                                        "Error: Longitude must be between -180 and 180!"
                                            .to_string(),
                                    );
                                    self.settings_edit_mode = true;
                                }
                            } else {
                                self.settings_error_msg =
                                    Some("Error: Invalid float value!".to_string());
                                self.settings_edit_mode = true;
                            }
                        }
                        _ => {}
                    }
                    self.update_highlight_counts();
                }
                KeyCode::Esc => {
                    self.settings_edit_mode = false;
                    self.settings_error_msg = None;
                }
                KeyCode::Backspace => {
                    self.settings_edit_buffer.pop();
                }
                KeyCode::Char(c) => {
                    self.settings_edit_buffer.push(c);
                }
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('c') => {
                if self.settings_confirm_clear_db {
                    self.settings_confirm_clear_db = false;
                    self.settings_success_msg =
                        Some("[INFO] Database clear cancelled.".to_string());
                } else {
                    self.view_mode = ViewMode::Main;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings_success_msg = None;
                self.settings_error_msg = None;
                self.settings_selected_field = match self.settings_selected_field {
                    SettingsField::Keywords => SettingsField::AiSearchPrefix,
                    SettingsField::AiSearchPrefix => SettingsField::FetchIntervalActive,
                    SettingsField::FetchIntervalActive => SettingsField::FetchIntervalIdle,
                    SettingsField::FetchIntervalIdle => SettingsField::ActiveHoursStart,
                    SettingsField::ActiveHoursStart => SettingsField::ActiveHoursEnd,
                    SettingsField::ActiveHoursEnd => SettingsField::Theme,
                    SettingsField::Theme => SettingsField::DatabaseCleanup,
                    SettingsField::DatabaseCleanup => SettingsField::DatabaseVacuum,
                    SettingsField::DatabaseVacuum => SettingsField::DatabaseClear,
                    SettingsField::DatabaseClear => SettingsField::AddGoogleAlert,
                    SettingsField::AddGoogleAlert => SettingsField::AddCustomFeedUrl,
                    SettingsField::AddCustomFeedUrl => SettingsField::AddCustomFeedName,
                    SettingsField::AddCustomFeedName => SettingsField::AddCustomFeedCat,
                    SettingsField::AddCustomFeedCat => SettingsField::DeleteCustomSource,
                    SettingsField::DeleteCustomSource => SettingsField::AiProvider,
                    SettingsField::AiProvider => SettingsField::AiApiKey,
                    SettingsField::AiApiKey => SettingsField::AiModel,
                    SettingsField::AiModel => SettingsField::AiBaseUrl,
                    SettingsField::AiBaseUrl => SettingsField::WeatherLatitude,
                    SettingsField::WeatherLatitude => SettingsField::WeatherLongitude,
                    SettingsField::WeatherLongitude => SettingsField::AdFilterEnabled,
                    SettingsField::AdFilterEnabled => SettingsField::FilterKeywords,
                    SettingsField::FilterKeywords => SettingsField::Keywords,
                };
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings_success_msg = None;
                self.settings_error_msg = None;
                self.settings_selected_field = match self.settings_selected_field {
                    SettingsField::Keywords => SettingsField::FilterKeywords,
                    SettingsField::FilterKeywords => SettingsField::AdFilterEnabled,
                    SettingsField::AdFilterEnabled => SettingsField::WeatherLongitude,
                    SettingsField::WeatherLongitude => SettingsField::WeatherLatitude,
                    SettingsField::WeatherLatitude => SettingsField::AiBaseUrl,
                    SettingsField::AiBaseUrl => SettingsField::AiModel,
                    SettingsField::AiModel => SettingsField::AiApiKey,
                    SettingsField::AiApiKey => SettingsField::AiProvider,
                    SettingsField::AiProvider => SettingsField::DeleteCustomSource,
                    SettingsField::DeleteCustomSource => SettingsField::AddCustomFeedCat,
                    SettingsField::AddCustomFeedCat => SettingsField::AddCustomFeedName,
                    SettingsField::AddCustomFeedName => SettingsField::AddCustomFeedUrl,
                    SettingsField::AddCustomFeedUrl => SettingsField::AddGoogleAlert,
                    SettingsField::AddGoogleAlert => SettingsField::DatabaseClear,
                    SettingsField::DatabaseClear => SettingsField::DatabaseVacuum,
                    SettingsField::DatabaseVacuum => SettingsField::DatabaseCleanup,
                    SettingsField::DatabaseCleanup => SettingsField::Theme,
                    SettingsField::Theme => SettingsField::ActiveHoursEnd,
                    SettingsField::ActiveHoursEnd => SettingsField::ActiveHoursStart,
                    SettingsField::ActiveHoursStart => SettingsField::FetchIntervalIdle,
                    SettingsField::FetchIntervalIdle => SettingsField::FetchIntervalActive,
                    SettingsField::FetchIntervalActive => SettingsField::AiSearchPrefix,
                    SettingsField::AiSearchPrefix => SettingsField::Keywords,
                };
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.settings_selected_field == SettingsField::Keywords {
                    if self.settings_selected_keyword_idx < self.config.highlight_keywords.len() {
                        self.settings_selected_keyword_idx += 1;
                    }
                } else if self.settings_selected_field == SettingsField::FilterKeywords {
                    if self.settings_selected_filter_keyword_idx < self.config.filter_keywords.len()
                    {
                        self.settings_selected_filter_keyword_idx += 1;
                    }
                } else if self.settings_selected_field == SettingsField::DeleteCustomSource {
                    if !self.custom_sources_list.is_empty()
                        && self.selected_custom_source_idx + 1 < self.custom_sources_list.len()
                    {
                        self.selected_custom_source_idx += 1;
                    }
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.settings_selected_field == SettingsField::Keywords {
                    if self.settings_selected_keyword_idx > 0 {
                        self.settings_selected_keyword_idx -= 1;
                    }
                } else if self.settings_selected_field == SettingsField::FilterKeywords {
                    if self.settings_selected_filter_keyword_idx > 0 {
                        self.settings_selected_filter_keyword_idx -= 1;
                    }
                } else if self.settings_selected_field == SettingsField::DeleteCustomSource {
                    if self.selected_custom_source_idx > 0 {
                        self.selected_custom_source_idx -= 1;
                    }
                }
            }
            KeyCode::Enter => match self.settings_selected_field {
                SettingsField::Keywords => {
                    self.settings_edit_mode = true;
                    if self.settings_selected_keyword_idx < self.config.highlight_keywords.len() {
                        self.settings_edit_buffer = self.config.highlight_keywords
                            [self.settings_selected_keyword_idx]
                            .clone();
                    } else {
                        self.settings_edit_buffer.clear();
                    }
                }
                SettingsField::FilterKeywords => {
                    self.settings_edit_mode = true;
                    if self.settings_selected_filter_keyword_idx < self.config.filter_keywords.len()
                    {
                        self.settings_edit_buffer = self.config.filter_keywords
                            [self.settings_selected_filter_keyword_idx]
                            .clone();
                    } else {
                        self.settings_edit_buffer.clear();
                    }
                }
                SettingsField::AdFilterEnabled => {
                    self.config.ad_filter_enabled = !self.config.ad_filter_enabled;
                    let _ = self.config.save();
                }
                SettingsField::AiSearchPrefix => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.ai_search_prefix.clone();
                }
                SettingsField::FetchIntervalActive => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer =
                        self.config.fetch_interval_active_seconds.to_string();
                }
                SettingsField::FetchIntervalIdle => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.fetch_interval_idle_seconds.to_string();
                }
                SettingsField::ActiveHoursStart => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.active_hours_start.to_string();
                }
                SettingsField::ActiveHoursEnd => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.active_hours_end.to_string();
                }
                SettingsField::Theme => {
                    self.config.theme = match self.config.theme {
                        Theme::Black => Theme::White,
                        Theme::White => Theme::DeepBlue,
                        Theme::DeepBlue => Theme::Matrix,
                        Theme::Matrix => Theme::Black,
                    };
                    let _ = self.config.save();
                }
                SettingsField::DatabaseCleanup => {
                    let policy = self.config.retention.clone();
                    match self.db.cleanup_old_data(&policy) {
                        Ok(deleted) => {
                            self.settings_success_msg = Some(format!(
                                "[SUCCESS] Database cleanup deleted {} old records!",
                                deleted
                            ));
                        }
                        Err(e) => {
                            self.settings_error_msg = Some(format!("Cleanup error: {}", e));
                        }
                    }
                    if let Ok(stats) = self.db.get_stats() {
                        self.stats = stats;
                    }
                }
                SettingsField::DatabaseVacuum => match self.db.vacuum() {
                    Ok(_) => {
                        self.settings_success_msg =
                            Some("[SUCCESS] Database vacuum completed successfully!".to_string());
                    }
                    Err(e) => {
                        self.settings_error_msg = Some(format!("Vacuum error: {}", e));
                    }
                },
                SettingsField::DatabaseClear => {
                    if self.settings_confirm_clear_db {
                        match self.db.clear_all_news() {
                            Ok(_) => {
                                self.settings_success_msg = Some(
                                    "[SUCCESS] All news items cleared from database!".to_string(),
                                );
                                self.fetch_items_from_db();
                            }
                            Err(e) => {
                                self.settings_error_msg =
                                    Some(format!("Clear database error: {}", e));
                            }
                        }
                        self.settings_confirm_clear_db = false;
                        if let Ok(stats) = self.db.get_stats() {
                            self.stats = stats;
                        }
                    } else {
                        self.settings_confirm_clear_db = true;
                    }
                }
                SettingsField::AddGoogleAlert => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer.clear();
                    self.settings_error_msg = None;
                }
                SettingsField::AddCustomFeedUrl => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.custom_feed_url.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::AddCustomFeedName => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.custom_feed_name.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::AddCustomFeedCat => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.custom_feed_cat.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::DeleteCustomSource => {
                    if !self.custom_sources_list.is_empty()
                        && self.selected_custom_source_idx < self.custom_sources_list.len()
                    {
                        let (url, _, _) =
                            &self.custom_sources_list[self.selected_custom_source_idx];
                        let _ = self.db.delete_custom_source(url);
                        self.custom_sources_list = self.db.get_custom_sources().unwrap_or_default();
                        if self.selected_custom_source_idx >= self.custom_sources_list.len()
                            && !self.custom_sources_list.is_empty()
                        {
                            self.selected_custom_source_idx = self.custom_sources_list.len() - 1;
                        }
                    }
                }
                SettingsField::AiProvider => {
                    self.config.ai_provider = match self.config.ai_provider {
                        crate::config::AiProvider::Gemini => crate::config::AiProvider::OpenAi,
                        crate::config::AiProvider::OpenAi => crate::config::AiProvider::DeepSeek,
                        crate::config::AiProvider::DeepSeek => crate::config::AiProvider::Groq,
                        crate::config::AiProvider::Groq => crate::config::AiProvider::Ollama,
                        crate::config::AiProvider::Ollama => crate::config::AiProvider::Gemini,
                    };
                    let _ = self.config.save();
                }
                SettingsField::AiApiKey => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.ai_api_key.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::AiModel => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.ai_model.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::AiBaseUrl => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.ai_base_url.clone();
                    self.settings_error_msg = None;
                }
                SettingsField::WeatherLatitude => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.weather_latitude.to_string();
                    self.settings_error_msg = None;
                }
                SettingsField::WeatherLongitude => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer = self.config.weather_longitude.to_string();
                    self.settings_error_msg = None;
                }
            },
            KeyCode::Char('d') | KeyCode::Delete => {
                if self.settings_selected_field == SettingsField::Keywords
                    && !self.config.highlight_keywords.is_empty()
                {
                    if self.settings_selected_keyword_idx < self.config.highlight_keywords.len() {
                        self.config
                            .highlight_keywords
                            .remove(self.settings_selected_keyword_idx);
                        if self.settings_selected_keyword_idx
                            >= self.config.highlight_keywords.len()
                            && self.settings_selected_keyword_idx > 0
                        {
                            self.settings_selected_keyword_idx -= 1;
                        }
                        let _ = self.config.save();
                        self.update_highlight_counts();
                    }
                } else if self.settings_selected_field == SettingsField::FilterKeywords
                    && !self.config.filter_keywords.is_empty()
                {
                    if self.settings_selected_filter_keyword_idx < self.config.filter_keywords.len()
                    {
                        self.config
                            .filter_keywords
                            .remove(self.settings_selected_filter_keyword_idx);
                        if self.settings_selected_filter_keyword_idx
                            >= self.config.filter_keywords.len()
                            && self.settings_selected_filter_keyword_idx > 0
                        {
                            self.settings_selected_filter_keyword_idx -= 1;
                        }
                        let _ = self.config.save();
                    }
                } else if self.settings_selected_field == SettingsField::DeleteCustomSource {
                    if !self.custom_sources_list.is_empty()
                        && self.selected_custom_source_idx < self.custom_sources_list.len()
                    {
                        let (url, _, _) =
                            &self.custom_sources_list[self.selected_custom_source_idx];
                        let _ = self.db.delete_custom_source(url);
                        self.custom_sources_list = self.db.get_custom_sources().unwrap_or_default();
                        if self.selected_custom_source_idx >= self.custom_sources_list.len()
                            && !self.custom_sources_list.is_empty()
                        {
                            self.selected_custom_source_idx = self.custom_sources_list.len() - 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Handle periodic TUI timer tick for background database polling and state refresh.
    pub fn on_tick(&mut self) {
        use std::sync::atomic::Ordering;
        let current_change = self.db.get_change_count();

        let now = chrono::Utc::now().timestamp();
        let next = self.db.next_fetch_timestamp.load(Ordering::Relaxed);
        self.refresh_countdown = (next - now).max(0);

        let query_changed = self.search_query != self.last_search_query;
        let category_changed = self.selected_category != self.last_selected_category;
        let db_changed = current_change > self.last_db_change;
        let searching_changed = self.is_searching != self.last_is_searching;

        if db_changed || query_changed || category_changed || searching_changed {
            if db_changed {
                self.category_cache.clear();
                if let Ok(stats) = self.db.get_stats() {
                    self.stats = stats;
                }
                self.update_highlight_counts();
                if self.view_mode == ViewMode::Insights {
                    self.load_insights_data();
                }
            }
            self.fetch_items_from_db();
            self.last_db_change = current_change;
            self.last_search_query = self.search_query.clone();
            self.last_selected_category = self.selected_category;
            self.last_is_searching = self.is_searching;
        }
    }

    /// Primary keyboard event handler routing inputs to active TUI view modes.
    pub fn on_key(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        use std::sync::Arc;
        use std::sync::atomic::Ordering;

        if self.is_showing_help {
            self.is_showing_help = false;
            return;
        }

        if !self.is_searching && !self.settings_edit_mode {
            if key.code == KeyCode::Char('1') {
                self.view_mode = ViewMode::Main;
                return;
            }
            if key.code == KeyCode::Char('2') {
                self.view_mode = ViewMode::Brief;
                if let Some(b) = crate::intel::load_cached_brief() {
                    self.ai_brief = Some(b);
                } else {
                    self.fetch_brief_async();
                }
                return;
            }
        }

        if self.boss_mode {
            match key.code {
                KeyCode::Char('b') | KeyCode::Esc => {
                    self.boss_mode = false;
                }
                _ => {}
            }
            return;
        }

        if self.view_mode == ViewMode::Insights {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('i') => {
                    self.view_mode = ViewMode::Main;
                }
                _ => {}
            }
            return;
        }

        if self.view_mode == ViewMode::Brief {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.view_mode = ViewMode::Main;
                }
                _ => {}
            }
            return;
        }

        if self.view_mode == ViewMode::Settings {
            self.handle_settings_input(key);
            return;
        }

        if self.view_mode == ViewMode::Reading {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.view_mode = ViewMode::Main;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.reading_scroll = self.reading_scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.reading_scroll = self.reading_scroll.saturating_sub(1);
                }
                KeyCode::Char('o') => {
                    if let Some(item) = self.items.get(self.selected_item) {
                        let mut query = item.title.clone();
                        if !self.config.ai_search_prefix.is_empty() {
                            query = format!("{} {}", self.config.ai_search_prefix, query);
                        }
                        let google_url = format!(
                            "https://www.google.com/search?q={}&newwindow=1&udm=50",
                            url_encode(&query)
                        );
                        let _ = webbrowser::open(&google_url);
                    }
                }
                _ => {}
            }
            return;
        }

        if self.is_searching {
            match key.code {
                KeyCode::Enter => {
                    self.is_searching = false;
                    self.fetch_items_from_db();
                }
                KeyCode::Esc => {
                    self.is_searching = false;
                    self.search_query.clear();
                    self.fetch_items_from_db();
                }
                KeyCode::Backspace => {
                    self.search_query.pop();
                    self.fetch_items_from_db();
                }
                KeyCode::Char(c) => {
                    self.search_query.push(c);
                    self.fetch_items_from_db();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            KeyCode::Char('/') => {
                self.is_searching = true;
                self.selected_item = 0;
            }
            KeyCode::Char('c') => {
                self.view_mode = ViewMode::Settings;
                self.custom_sources_list = self.db.get_custom_sources().unwrap_or_default();
                self.selected_custom_source_idx = 0;
                self.settings_error_msg = None;
            }
            KeyCode::Char('i') => {
                self.view_mode = ViewMode::Insights;
                self.load_insights_data();
            }
            KeyCode::Char('?') | KeyCode::F(1) => {
                self.is_showing_help = true;
            }
            KeyCode::Char('t') => {
                self.config.theme = match self.config.theme {
                    Theme::Black => Theme::White,
                    Theme::White => Theme::DeepBlue,
                    Theme::DeepBlue => Theme::Matrix,
                    Theme::Matrix => Theme::Black,
                };
                let _ = self.config.save();
            }
            KeyCode::Char('b') => {
                self.boss_mode = true;
            }
            KeyCode::Char('H') => {
                self.show_highlights_only = !self.show_highlights_only;
                self.selected_item = 0;
                self.fetch_items_from_db();
            }
            KeyCode::Char('m') => {
                let cat = if self.categories[self.selected_category] == "All" {
                    None
                } else {
                    Some(self.categories[self.selected_category])
                };
                let _ = self.db.mark_all_as_read(cat);
                self.fetch_items_from_db();
                self.update_highlight_counts();
            }
            KeyCode::Char('r') => {
                let db_clone = Arc::clone(&self.db);
                let config_clone = self.config.clone();
                tokio::spawn(async move {
                    db_clone.is_syncing.store(true, Ordering::Relaxed);
                    let mut sources = crate::sources::get_sources();
                    if let Ok(customs) = db_clone.get_custom_sources() {
                        for (url, category, source_name) in customs {
                            sources.push(crate::sources::FeedSource {
                                url: Cow::Owned(url),
                                category: Cow::Owned(category),
                                source_name: Cow::Owned(source_name),
                            });
                        }
                    }

                    use futures::stream::{self, StreamExt};
                    let db_ref = &db_clone;
                    let skip_remaining = Arc::new(std::sync::atomic::AtomicBool::new(false));

                    stream::iter(sources)
                        .map(|source| {
                            let db = Arc::clone(db_ref);
                            let url = source.url.to_string();
                            let source_name = source.source_name.to_string();
                            let category = source.category.to_string();
                            let skip = Arc::clone(&skip_remaining);
                            let config = config_clone.clone();
                            async move {
                                if skip.load(Ordering::Relaxed) {
                                    return;
                                }
                                let mut final_url = url.clone();
                                if !config.ai_search_prefix.is_empty()
                                    && let Some(pos) = final_url.find("?q=")
                                {
                                    let (base, query_part) = final_url.split_at(pos + 3);
                                    let encoded_prefix = url_encode(&config.ai_search_prefix);
                                    final_url =
                                        format!("{}{}%20{}", base, encoded_prefix, query_part);
                                }
                                let fetch_result =
                                    crate::scraper::Scraper::fetch_raw(&final_url).await;
                                let mut fetch_success = false;
                                let mut latency = 0;
                                if let Ok((bytes, lat)) = fetch_result {
                                    latency = lat;
                                    let cursor = std::io::Cursor::new(bytes);
                                    if let Ok(feed) = feed_rs::parser::parse(cursor) {
                                        fetch_success = true;
                                        let mut items = Vec::new();
                                        for entry in feed.entries {
                                            let title = entry
                                                .title
                                                .map(|t| t.content)
                                                .unwrap_or_else(|| "No Title".to_string());
                                            let item_url = entry
                                                .links
                                                .first()
                                                .map(|l| l.href.clone())
                                                .unwrap_or_default();
                                            let description = entry
                                                .summary
                                                .map(|s| html2md::parse_html(&s.content));
                                            let mut timestamp = entry
                                                .published
                                                .map(|d| d.timestamp())
                                                .unwrap_or_else(|| chrono::Utc::now().timestamp());
                                            let now_ts = chrono::Utc::now().timestamp();
                                            if timestamp > now_ts + 600 {
                                                timestamp = now_ts;
                                            }
                                            if !item_url.is_empty() {
                                                let datetime = chrono::Utc
                                                    .timestamp_opt(timestamp, 0)
                                                    .latest()
                                                    .unwrap_or_else(|| {
                                                        chrono::Utc.timestamp_opt(0, 0).unwrap()
                                                    });
                                                let offset =
                                                    chrono::FixedOffset::east_opt(7 * 3600)
                                                        .unwrap();
                                                let local_datetime =
                                                    datetime.with_timezone(&offset);
                                                let formatted_time =
                                                    local_datetime.format("%H:%M").to_string();
                                                let formatted_source = format!("[{}]", source_name);
                                                items.push(NewsItem {
                                                    title,
                                                    source: source_name.clone(),
                                                    category: category.clone(),
                                                    url: item_url,
                                                    description,
                                                    timestamp,
                                                    formatted_time,
                                                    formatted_source,
                                                    read: false,
                                                });
                                            }
                                        }
                                        if !items.is_empty() {
                                            let _ = db.insert_items(&items);
                                        }
                                    }
                                }
                                let _ = db.update_feed_status(
                                    &url,
                                    &source_name,
                                    fetch_success,
                                    latency,
                                );
                            }
                        })
                        .buffer_unordered(8)
                        .collect::<Vec<_>>()
                        .await;

                    db_clone.is_syncing.store(false, Ordering::Relaxed);
                    let now_ts = chrono::Utc::now().timestamp();
                    db_clone.next_fetch_timestamp.store(
                        now_ts + config_clone.fetch_interval_active_seconds as i64,
                        Ordering::Relaxed,
                    );
                });
            }
            KeyCode::Char('o') => {
                if let Some(item) = self.items.get(self.selected_item) {
                    let mut query = item.title.clone();
                    if !self.config.ai_search_prefix.is_empty() {
                        query = format!("{} {}", self.config.ai_search_prefix, query);
                    }
                    let google_url = format!(
                        "https://www.google.com/search?q={}&newwindow=1&udm=50",
                        url_encode(&query)
                    );
                    let _ = webbrowser::open(&google_url);
                }
            }
            KeyCode::Esc => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.fetch_items_from_db();
                }
            }
            KeyCode::Enter => {
                if self.view_mode == ViewMode::Main
                    && let Some(item) = self.items.get(self.selected_item)
                {
                    self.view_mode = ViewMode::Reading;
                    self.reading_scroll = 0;
                    let url = item.url.clone();
                    let _ = self.db.mark_as_read(&url);
                    self.fetch_items_from_db();
                    self.update_highlight_counts();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.view_mode == ViewMode::Main
                    && !self.items.is_empty()
                    && self.selected_item < self.items.len() - 1
                {
                    self.selected_item += 1;
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.view_mode == ViewMode::Main && self.selected_item > 0 {
                    self.selected_item -= 1;
                }
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Tab
                if self.view_mode == ViewMode::Main
                    && self.selected_category < self.categories.len() - 1 =>
            {
                self.selected_category += 1;
                self.selected_item = 0;
                self.fetch_items_from_db();
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::BackTab
                if self.view_mode == ViewMode::Main && self.selected_category > 0 =>
            {
                self.selected_category -= 1;
                self.selected_item = 0;
                self.fetch_items_from_db();
            }
            _ => {}
        }
    }
}

fn url_encode(s: &str) -> String {
    let mut encoded = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(b as char);
            }
            b' ' => {
                encoded.push('+');
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", b));
            }
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_query_memoization_cache() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_memo.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let mut app = App::new(db.clone(), config);
        app.categories = vec!["All", "Indonesia"];

        // Initially cache keys are blank
        assert_ne!(app.last_db_change, db.get_change_count());

        // Perform first fetch
        app.fetch_items_from_db();
        let first_change_time = app.last_db_change;
        assert_eq!(first_change_time, db.get_change_count());

        // Call again with no changes, should hit cache and NOT update last_db_change
        app.fetch_items_from_db();
        assert_eq!(app.last_db_change, first_change_time);

        // Perform insert to increase change counter
        let item = NewsItem {
            url: "https://example.com/memo-test".to_string(),
            title: "Memo Test".to_string(),
            description: None,
            category: "All".to_string(),
            timestamp: 1234567890,
            source: "Test".to_string(),
            formatted_time: String::new(),
            formatted_source: String::new(),
            read: false,
        };
        db.insert_item(item).unwrap();
        assert_ne!(db.get_change_count(), first_change_time);

        // Call fetch_items_from_db again, should cache miss and update last_db_change
        app.fetch_items_from_db();
        assert_eq!(app.last_db_change, db.get_change_count());
    }

    #[test]
    fn test_app_initialization() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_app_init.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let app = App::new(db, config);
        assert_eq!(app.view_mode, ViewMode::Main);
        assert_eq!(app.selected_category, 0);
        assert_eq!(app.selected_item, 0);
        assert!(!app.should_quit);
        assert!(!app.is_searching);
        assert!(!app.is_showing_help);
    }

    #[test]
    fn test_get_local_ip_and_network_type() {
        let ip = get_local_ip();
        assert!(!ip.is_empty());

        assert_eq!(get_network_type("127.0.0.1"), "Loopback/Offline");
        assert_eq!(get_network_type("192.168.1.100"), "LAN/WiFi (Private)");
        assert_eq!(get_network_type("10.0.0.1"), "LAN/WiFi (Private)");
        assert_eq!(get_network_type("8.8.8.8"), "WAN/Cellular (Public)");
    }

    #[test]
    fn test_url_encode_app() {
        assert_eq!(url_encode("hello world"), "hello+world");
        assert_eq!(url_encode("test&query=1"), "test%26query%3D1");
    }

    #[test]
    fn test_app_on_key_navigation() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_nav.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let mut app = App::new(db, config);

        // Test mode switches
        let press = |code| KeyEvent::new(code, KeyModifiers::NONE);

        app.on_key(press(KeyCode::Char('c')));
        assert_eq!(app.view_mode, ViewMode::Settings);

        app.on_key(press(KeyCode::Esc));
        assert_eq!(app.view_mode, ViewMode::Main);

        app.on_key(press(KeyCode::Char('i')));
        assert_eq!(app.view_mode, ViewMode::Insights);

        app.on_key(press(KeyCode::Char('i')));
        assert_eq!(app.view_mode, ViewMode::Main);

        app.on_key(press(KeyCode::Char('2')));
        assert_eq!(app.view_mode, ViewMode::Brief);

        app.on_key(press(KeyCode::Char('1')));
        assert_eq!(app.view_mode, ViewMode::Main);

        // Test theme toggle
        let initial_theme = app.config.theme;
        app.on_key(press(KeyCode::Char('t')));
        assert_ne!(app.config.theme, initial_theme);

        // Test boss mode toggle
        app.on_key(press(KeyCode::Char('b')));
        assert!(app.boss_mode);
        app.on_key(press(KeyCode::Char('b')));
        assert!(!app.boss_mode);

        // Test search mode toggle
        app.on_key(press(KeyCode::Char('/')));
        assert!(app.is_searching);
        app.on_key(press(KeyCode::Char('r')));
        app.on_key(press(KeyCode::Char('u')));
        app.on_key(press(KeyCode::Char('s')));
        app.on_key(press(KeyCode::Char('t')));
        assert_eq!(app.search_query, "rust");
        app.on_key(press(KeyCode::Enter));
        assert!(!app.is_searching);

        // Test quit toggle
        app.on_key(press(KeyCode::Char('q')));
        assert!(app.should_quit);
    }

    #[test]
    fn test_app_settings_input_handling() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_settings.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let mut app = App::new(db, config);
        app.view_mode = ViewMode::Settings;
        app.settings_selected_field = SettingsField::Keywords;

        let press = |code| KeyEvent::new(code, KeyModifiers::NONE);

        // Navigate fields
        app.on_key(press(KeyCode::Up));
        assert_eq!(app.settings_selected_field, SettingsField::FilterKeywords);

        app.on_key(press(KeyCode::Down));
        assert_eq!(app.settings_selected_field, SettingsField::Keywords);

        // Toggle edit mode
        app.on_key(press(KeyCode::Enter));
        assert!(app.settings_edit_mode);

        // Type new keyword
        app.on_key(press(KeyCode::Char('A')));
        app.on_key(press(KeyCode::Char('I')));
        assert_eq!(app.settings_edit_buffer, "IndonesiaAI");

        app.on_key(press(KeyCode::Enter));
        assert!(!app.settings_edit_mode);
    }

    #[test]
    fn test_app_load_insights_data() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_insights.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let mut app = App::new(db.clone(), config);

        let item = NewsItem {
            url: "https://example.com/insight-1".to_string(),
            title: "Artificial Intelligence and Machine Learning in 2026".to_string(),
            description: Some("AI technology is advancing rapidly.".to_string()),
            category: "Technology".to_string(),
            timestamp: 1700000000,
            source: "Tech Crunch".to_string(),
            formatted_time: "12:00".to_string(),
            formatted_source: "[Tech Crunch]".to_string(),
            read: false,
        };
        db.insert_items(&[item]).unwrap();

        app.load_insights_data();
        assert!(app.insights_data.is_some());
        let insights = app.insights_data.unwrap();
        assert!(!insights.top_keywords.is_empty());
        assert!(!insights.top_sources.is_empty());
    }
}
