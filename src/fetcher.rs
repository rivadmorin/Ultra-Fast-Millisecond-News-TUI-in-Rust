//! News fetcher engine performing asynchronous parallel RSS crawling, HTML scraping, and database persistence.

use crate::config::Config;
use crate::db::{Db, NewsItem};
use crate::scraper::Scraper;
use crate::sources::get_sources;
use chrono::{Datelike, TimeZone, Timelike, Utc};
use log::{error, info};
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use tokio::time::Instant;
use tokio::time::{Duration, sleep};

lazy_static::lazy_static! {
    static ref DOMAIN_LIMITS: Mutex<HashMap<String, Instant>> = Mutex::new(HashMap::new());
}

/// Helper function to extract hostname domain from full URL string.
fn get_domain(url: &str) -> Option<&str> {
    let s = url.trim_start_matches("http://").trim_start_matches("https://");
    s.split('/').next()
}

/// Percent-encode string for safe URL query parameter insertion.
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

/// Internal accumulator item for parsing streaming RSS elements.
struct FetchRssItem {
    pub title: String,
    pub link: String,
    pub description: String,
    pub pub_date: String,
}

impl crate::rss_parser::GradualRssItem for FetchRssItem {
    /// Initialize empty FetchRssItem buffer.
    fn init() -> Self {
        Self {
            title: String::new(),
            link: String::new(),
            description: String::new(),
            pub_date: String::new(),
        }
    }

    /// Populate accumulator field from parsed XML node.
    fn populate(&mut self, node: crate::rss_parser::XmlNode) {
        let content = node.value.or(node.cdata).unwrap_or_default();
        match node.tag.to_lowercase().as_str() {
            "title" => self.title = content,
            "link" => self.link = content,
            "description" => self.description = content,
            "pubdate" | "published" | "dc:date" => self.pub_date = content,
            _ => {}
        }
    }
}

/// Parse RFC2822/RFC3339 publication date string into unix timestamp seconds.
fn parse_pub_date(pub_date: &str) -> Option<i64> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(pub_date) {
        return Some(dt.timestamp());
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(pub_date) {
        return Some(dt.timestamp());
    }
    None
}

/// Check if article title or description matches advertisement or spam keyword filter rules.
fn is_ad_or_spam(title: &str, description: Option<&str>, config: &Config) -> bool {
    if !config.ad_filter_enabled {
        return false;
    }
    let lower_title = title.to_lowercase();
    let lower_desc = description.unwrap_or("").to_lowercase();

    for kw in &config.filter_keywords {
        let lkw = kw.to_lowercase();
        if lower_title.contains(&lkw) || lower_desc.contains(&lkw) {
            return true;
        }
    }
    false
}

/// Start background news fetcher worker loop crawling active RSS sources.
pub async fn start_fetcher(
    db: Arc<Db>,
    _initial_config: Config,
    mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
) {
    let static_sources = get_sources();
    let mut last_maintenance_day = Utc::now().day();

    loop {
        // Reload config on every cycle to reflect TUI updates instantly
        let config = Config::load();

        let now = Utc::now();
        let hour = now.hour();

        if hour == 3 && now.day() != last_maintenance_day {
            info!("Running daily maintenance...");
            let _ = db.cleanup_old_data(&config.retention);
            let _ = db.vacuum();
            last_maintenance_day = now.day();
        }

        let is_active = (config.active_hours_start..config.active_hours_end).contains(&hour);

        let interval_secs = if is_active {
            config.fetch_interval_active_seconds
        } else {
            config.fetch_interval_idle_seconds
        };

        // Combine static sources and custom sources from database
        let mut sources = static_sources.clone();
        if let Ok(customs) = db.get_custom_sources() {
            for (url, category, source_name) in customs {
                sources.push(crate::sources::FeedSource {
                    url: Cow::Owned(url),
                    category: Cow::Owned(category),
                    source_name: Cow::Owned(source_name),
                });
            }
        }

        // Sort sources by URL to get a stable, identical order
        let mut stable_sources = sources.clone();
        stable_sources.sort_by(|a, b| a.url.cmp(&b.url));

        // Shuffle sources deterministically to interleave categories on this node
        let mut shuffled_sources = stable_sources;
        let mut seed = 123456789u64;
        for i in (1..shuffled_sources.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (seed % (i as u64 + 1)) as usize;
            shuffled_sources.swap(i, j);
        }

        info!(
            "Starting fetch cycle: crawling {} feeds (Mode: {})",
            shuffled_sources.len(),
            if is_active { "Active" } else { "Idle" }
        );

        db.is_syncing.store(true, Ordering::Relaxed);

        use futures::stream::{self, StreamExt};
        let db_ref = &db;
        let config_ref = &config;

        // Track domain failures per-cycle for circuit breaking
        let domain_failures = Arc::new(Mutex::new(HashMap::<String, usize>::new()));

        stream::iter(shuffled_sources)
            .map(|source| {
                let db = Arc::clone(db_ref);
                let url = source.url.to_string();
                let source_name = source.source_name.to_string();
                let category = source.category.to_string();
                let config = config_ref.clone();
                let failures = Arc::clone(&domain_failures);

                async move {
                    let start_time = Instant::now();
                    let mut final_url = url.clone();
                    // Apply AI Search Prefix globally to any RSS feed url containing ?q= if not empty
                    if !config.ai_search_prefix.is_empty()
                        && let Some(pos) = final_url.find("?q=")
                    {
                        let (base, query_part) = final_url.split_at(pos + 3);
                        let encoded_prefix = url_encode(&config.ai_search_prefix);
                        final_url = format!("{}{}%20{}", base, encoded_prefix, query_part);
                    }

                    let domain = get_domain(&final_url).unwrap_or("unknown").to_string();

                    // Per-host/domain Circuit Breaker check
                    {
                        let fail_map = failures.lock().unwrap();
                        if let Some(&count) = fail_map.get(&domain)
                            && count >= 3
                        {
                            log::warn!("Domain {} circuit breaker active. Skipping fetch.", domain);
                            let latency = start_time.elapsed().as_millis() as u64;
                            let _ = db.update_feed_status(&url, &source_name, false, latency);
                            return;
                        }
                    }

                    // Per-host/domain Politeness Rate Limiting
                    let now_instant = Instant::now();
                    let delay_duration = {
                        let mut limits = DOMAIN_LIMITS.lock().unwrap();
                        let next_allowed = limits.entry(domain.clone()).or_insert(now_instant);
                        if *next_allowed > now_instant {
                            let delay = *next_allowed - now_instant;
                            *next_allowed += Duration::from_millis(500);
                            Some(delay)
                        } else {
                            *next_allowed = now_instant + Duration::from_millis(500);
                            None
                        }
                    };

                    if let Some(delay) = delay_duration {
                        sleep(delay).await;
                    }

                    let fetch_result = Scraper::fetch_raw(&final_url).await;
                    let mut fetch_success = false;
                    let latency_ms;

                    match fetch_result {
                        Ok((bytes, latency)) => {
                            latency_ms = latency;
                            let mut items = Vec::new();
                            let mut has_items = false;

                            // Try custom streaming RSS parser first
                            let cursor = Cursor::new(bytes.clone());
                            let mut rss_parser =
                                crate::rss_parser::RssParser::<FetchRssItem, _>::new(cursor).await;

                            while let Some(item) = rss_parser.next().await {
                                if !item.title.is_empty() && !item.link.is_empty() {
                                    has_items = true;
                                    let title = item.title;
                                    let item_url = item.link;
                                    let description = if item.description.is_empty() {
                                        None
                                    } else {
                                        Some(html2md::parse_html(&item.description))
                                    };

                                    // Ad / Spam Filter
                                    if is_ad_or_spam(&title, description.as_deref(), &config) {
                                        log::info!("Filtered ad/spam article: {}", title);
                                        continue;
                                    }

                                    let pub_date_str = item.pub_date;
                                    let mut timestamp = parse_pub_date(&pub_date_str)
                                        .unwrap_or_else(|| Utc::now().timestamp());

                                    let now_ts = Utc::now().timestamp();
                                    if timestamp > now_ts + 600 {
                                        timestamp = now_ts;
                                    }

                                    if !item_url.is_empty() {
                                        let datetime = Utc
                                            .timestamp_opt(timestamp, 0)
                                            .latest()
                                            .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());
                                        let offset =
                                            chrono::FixedOffset::east_opt(7 * 3600).unwrap();
                                        let local_datetime = datetime.with_timezone(&offset);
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
                            }

                            if !has_items {
                                // Fallback to feed-rs
                                let cursor_fallback = Cursor::new(bytes);
                                if let Ok(feed) = feed_rs::parser::parse(cursor_fallback) {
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

                                        let description =
                                            entry.summary.map(|s| html2md::parse_html(&s.content));

                                        // Ad / Spam Filter
                                        if is_ad_or_spam(&title, description.as_deref(), &config) {
                                            log::info!("Filtered ad/spam article: {}", title);
                                            continue;
                                        }

                                        let mut timestamp = entry
                                            .published
                                            .map(|d| d.timestamp())
                                            .unwrap_or_else(|| Utc::now().timestamp());

                                        let now_ts = Utc::now().timestamp();
                                        if timestamp > now_ts + 600 {
                                            timestamp = now_ts;
                                        }

                                        if !item_url.is_empty() {
                                            let datetime = Utc
                                                .timestamp_opt(timestamp, 0)
                                                .latest()
                                                .unwrap_or_else(|| {
                                                    Utc.timestamp_opt(0, 0).unwrap()
                                                });
                                            let offset =
                                                chrono::FixedOffset::east_opt(7 * 3600).unwrap();
                                            let local_datetime = datetime.with_timezone(&offset);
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
                                }
                            }

                            if !items.is_empty() {
                                fetch_success = true;
                                {
                                    let mut fail_map = failures.lock().unwrap();
                                    fail_map.insert(domain.clone(), 0);
                                }

                                match db.insert_items(&items) {
                                    Err(e) => {
                                        error!(
                                            "Failed to insert items from {}: {}",
                                            source_name, e
                                        );
                                    }
                                    Ok(count) => {
                                        info!(
                                            "Successfully fetched and inserted {} items from {}",
                                            items.len(),
                                            source_name
                                        );
                                        if count > 0 {
                                            let has_highlight = items.iter().any(|item| {
                                                config.highlight_keywords.iter().any(|kw| {
                                                    !kw.is_empty()
                                                        && (item
                                                            .title
                                                            .to_lowercase()
                                                            .contains(&kw.to_lowercase())
                                                            || item
                                                                .description
                                                                .as_ref()
                                                                .map(|d| {
                                                                    d.to_lowercase().contains(
                                                                        &kw.to_lowercase(),
                                                                    )
                                                                })
                                                                .unwrap_or(false))
                                                })
                                            });
                                            if has_highlight {
                                                log::info!("New highlighted item detected from {}", source_name);
                                            }
                                        }
                                    }
                                }
                            } else {
                                error!(
                                    "Failed to parse feed {} via custom RSS stream and fallback",
                                    source_name
                                );
                            }
                        }
                        Err(e) => {
                            latency_ms = start_time.elapsed().as_millis() as u64;
                            error!(
                                "Failed to fetch source {} (domain: {}): {}",
                                source_name, domain, e
                            );
                            let mut fail_map = failures.lock().unwrap();
                            let entry = fail_map.entry(domain).or_insert(0);
                            *entry += 1;
                        }
                    }

                    let _ = db.update_feed_status(&url, &source_name, fetch_success, latency_ms);
                }
            })
            .buffer_unordered(config.worker_threads)
            .collect::<Vec<_>>()
            .await;

        db.is_syncing.store(false, Ordering::Relaxed);

        if let Err(e) = db.force_checkpoint() {
            log::warn!("Failed to run WAL checkpoint: {}", e);
        }

        let sleep_start_time = Utc::now().timestamp();
        db.next_fetch_timestamp
            .store(sleep_start_time + interval_secs as i64, Ordering::Relaxed);

        tokio::select! {
            _ = sleep(Duration::from_secs(interval_secs)) => {}
            _ = shutdown_rx.recv() => {
                log::info!("Fetcher loop shutting down gracefully...");
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetcher_url_encode() {
        assert_eq!(url_encode("hello world"), "hello%20world");
        assert_eq!(url_encode("foo@bar.com"), "foo%40bar.com");
    }

    #[test]
    fn test_fetcher_get_domain() {
        assert_eq!(get_domain("https://news.ycombinator.com/rss"), Some("news.ycombinator.com"));
        assert_eq!(get_domain("http://example.org/feed"), Some("example.org"));
    }
}
