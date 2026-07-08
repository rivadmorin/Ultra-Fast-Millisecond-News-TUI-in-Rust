use crate::config::{Config, Theme};
use crate::db::{Db, NewsItem};
use crate::scraper::Scraper;
use crate::sources::get_categories;
use std::sync::Arc;
use std::sync::atomic::Ordering;

pub enum AppEvent {
    Tick,
    Input(crossterm::event::KeyEvent),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Main,
    Reading,
    GlobalSearch,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsField {
    Keywords,
    FetchIntervalActive,
    FetchIntervalIdle,
    Theme,
}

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
}

impl App {
    pub fn new(db: Arc<Db>, config: Config) -> Self {
        let categories = get_categories();
        App {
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
        }
    }

    pub fn on_tick(&mut self) {
        let current_change = self.db.get_change_count();

        let now = chrono::Utc::now().timestamp();
        let next = self.db.next_fetch_timestamp.load(Ordering::Relaxed);
        self.refresh_countdown = (next - now).max(0);

        let query_changed = self.search_query != self.last_search_query;
        let category_changed = self.selected_category != self.last_selected_category;
        let db_changed = current_change > self.last_db_change;
        let searching_changed = self.is_searching != self.last_is_searching;

        #[allow(clippy::collapsible_if)]
        if self.view_mode != ViewMode::GlobalSearch
            && (db_changed || query_changed || category_changed || searching_changed)
        {
            self.fetch_items_from_db();
            #[allow(clippy::collapsible_if)]
            if db_changed {
                if let Ok(stats) = self.db.get_stats() {
                    self.stats = stats;
                }
            }
            self.last_db_change = current_change;
            self.last_search_query = self.search_query.clone();
            self.last_selected_category = self.selected_category;
            self.last_is_searching = self.is_searching;
        }
    }

    fn fetch_items_from_db(&mut self) {
        let cat = if self.selected_category == 0 {
            None
        } else {
            Some(self.categories[self.selected_category])
        };

        let search = if self.search_query.is_empty() {
            None
        } else {
            Some(self.search_query.as_str())
        };

        if let Ok(new_items) = self.db.get_latest_items(200, cat, search) {
            self.items = new_items;

            if self.items.is_empty() {
                self.selected_item = 0;
            } else if self.selected_item >= self.items.len() {
                self.selected_item = self.items.len() - 1;
            }
        }
    }

    fn perform_global_search(&mut self) {
        let query = self.search_query.clone();
        if query.is_empty() {
            return;
        }

        if let Ok(results) = Scraper::ddg_search(&query) {
            self.items = results
                .into_iter()
                .map(|a| NewsItem {
                    title: a.title,
                    source: "DuckDuckGo".to_string(),
                    category: "Global Search".to_string(),
                    url: a.source_url,
                    description: Some(a.content),
                    timestamp: chrono::Utc::now().timestamp(),
                    formatted_time: "NOW".to_string(),
                    formatted_source: "[SEARCH]".to_string(),
                })
                .collect();
            self.selected_item = 0;
            self.view_mode = ViewMode::GlobalSearch;
        }
    }

    #[allow(clippy::collapsible_if)]
    pub fn handle_settings_input(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;
        if self.settings_edit_mode {
            match key.code {
                KeyCode::Enter => {
                    self.settings_edit_mode = false;
                    match self.settings_selected_field {
                        SettingsField::Keywords => {
                            if !self.settings_edit_buffer.is_empty() {
                                self.config
                                    .highlight_keywords
                                    .push(self.settings_edit_buffer.clone());
                            }
                        }
                        SettingsField::FetchIntervalActive => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u64>() {
                                self.config.fetch_interval_active_seconds = val;
                            }
                        }
                        SettingsField::FetchIntervalIdle => {
                            if let Ok(val) = self.settings_edit_buffer.parse::<u64>() {
                                self.config.fetch_interval_idle_seconds = val;
                            }
                        }
                        _ => {}
                    }
                    let _ = self.config.save();
                }
                KeyCode::Esc => {
                    self.settings_edit_mode = false;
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
                self.view_mode = ViewMode::Main;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings_selected_field = match self.settings_selected_field {
                    SettingsField::Keywords => SettingsField::FetchIntervalActive,
                    SettingsField::FetchIntervalActive => SettingsField::FetchIntervalIdle,
                    SettingsField::FetchIntervalIdle => SettingsField::Theme,
                    SettingsField::Theme => SettingsField::Theme,
                };
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings_selected_field = match self.settings_selected_field {
                    SettingsField::Theme => SettingsField::FetchIntervalIdle,
                    SettingsField::FetchIntervalIdle => SettingsField::FetchIntervalActive,
                    SettingsField::FetchIntervalActive => SettingsField::Keywords,
                    SettingsField::Keywords => SettingsField::Keywords,
                };
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.settings_selected_field == SettingsField::Keywords {
                    if !self.config.highlight_keywords.is_empty()
                        && self.settings_selected_keyword_idx
                            < self.config.highlight_keywords.len() - 1
                    {
                        self.settings_selected_keyword_idx += 1;
                    }
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.settings_selected_field == SettingsField::Keywords {
                    if self.settings_selected_keyword_idx > 0 {
                        self.settings_selected_keyword_idx -= 1;
                    }
                }
            }
            KeyCode::Enter => match self.settings_selected_field {
                SettingsField::Keywords
                | SettingsField::FetchIntervalActive
                | SettingsField::FetchIntervalIdle => {
                    self.settings_edit_mode = true;
                    self.settings_edit_buffer.clear();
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
                    }
                }
            }
            _ => {}
        }
    }

    pub fn on_key(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;

        if self.is_showing_help {
            self.is_showing_help = false;
            return;
        }

        if self.view_mode == ViewMode::Settings {
            self.handle_settings_input(key);
            return;
        }
        if self.is_searching {
            match key.code {
                KeyCode::Enter => {
                    self.is_searching = false;
                    if self.view_mode == ViewMode::GlobalSearch
                        || self.search_query.starts_with('!')
                    {
                        if self.search_query.starts_with('!') {
                            self.search_query = self.search_query[1..].to_string();
                        }
                        self.perform_global_search();
                    } else {
                        self.fetch_items_from_db();
                    }
                }
                KeyCode::Esc => {
                    self.is_searching = false;
                    if self.view_mode != ViewMode::GlobalSearch {
                        self.fetch_items_from_db();
                    }
                }
                KeyCode::Backspace => {
                    self.search_query.pop();
                }
                KeyCode::Char(c) => {
                    self.search_query.push(c);
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                if self.view_mode == ViewMode::Reading {
                    self.view_mode = if self
                        .items
                        .first()
                        .map(|i| i.source.as_str() == "DuckDuckGo")
                        .unwrap_or(false)
                    {
                        ViewMode::GlobalSearch
                    } else {
                        ViewMode::Main
                    };
                } else if self.view_mode == ViewMode::GlobalSearch {
                    self.view_mode = ViewMode::Main;
                    self.search_query.clear();
                    self.fetch_items_from_db();
                } else if self.view_mode == ViewMode::Settings {
                    self.view_mode = ViewMode::Main;
                } else {
                    self.should_quit = true;
                }
            }
            KeyCode::Char('/') => {
                self.is_searching = true;
                self.selected_item = 0;
            }
            KeyCode::Char('s') => {
                self.is_searching = true;
                self.search_query.clear();
                self.view_mode = ViewMode::GlobalSearch;
            }
            KeyCode::Char('c') => {
                self.view_mode = ViewMode::Settings;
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
            }
            KeyCode::Char('o') => {
                if !self.items.is_empty() {
                    let url = &self.items[self.selected_item].url;
                    let _ = webbrowser::open(url);
                }
            }
            KeyCode::Esc => {
                if self.view_mode == ViewMode::Reading {
                    self.view_mode = if self
                        .items
                        .first()
                        .map(|i| i.source.as_str() == "DuckDuckGo")
                        .unwrap_or(false)
                    {
                        ViewMode::GlobalSearch
                    } else {
                        ViewMode::Main
                    };
                } else if self.view_mode == ViewMode::GlobalSearch {
                    self.view_mode = ViewMode::Main;
                    self.search_query.clear();
                    self.fetch_items_from_db();
                } else if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.fetch_items_from_db();
                }
            }
            KeyCode::Enter => {
                if !self.items.is_empty()
                    && (self.view_mode == ViewMode::Main
                        || self.view_mode == ViewMode::GlobalSearch)
                {
                    self.view_mode = ViewMode::Reading;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if (self.view_mode == ViewMode::Main || self.view_mode == ViewMode::GlobalSearch)
                    && !self.items.is_empty()
                    && self.selected_item < self.items.len() - 1
                {
                    self.selected_item += 1;
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if (self.view_mode == ViewMode::Main || self.view_mode == ViewMode::GlobalSearch)
                    && self.selected_item > 0
                {
                    self.selected_item -= 1;
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if self.view_mode == ViewMode::Main
                    && self.selected_category < self.categories.len() - 1
                {
                    self.selected_category += 1;
                    self.selected_item = 0;
                    self.fetch_items_from_db();
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.view_mode == ViewMode::Main && self.selected_category > 0 {
                    self.selected_category -= 1;
                    self.selected_item = 0;
                    self.fetch_items_from_db();
                }
            }
            _ => {}
        }
    }
}
