use crate::config::Config;
use crate::db::{Db, NewsItem};
use crate::scraper::Scraper;
use crate::sources::get_sources;
use chrono::{Datelike, TimeZone, Timelike, Utc};
use log::{error, info};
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

fn get_domain(url: &str) -> Option<&str> {
    let without_protocol = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let domain = without_protocol.split('/').next()?;
    Some(domain)
}

pub fn url_encode(s: &str) -> String {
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

struct FetchRssItem {
    pub title: Option<String>,
    pub link: Option<String>,
    pub description: Option<String>,
    pub pub_date: Option<String>,
}

impl crate::rss_parser::GradualRssItem for FetchRssItem {
    fn init() -> Self {
        FetchRssItem {
            title: None,
            link: None,
            description: None,
            pub_date: None,
        }
    }

    fn populate(&mut self, node: crate::rss_parser::XmlNode) {
        match node.tag.as_str() {
            "title" => self.title = node.value.or(node.cdata),
            "link" => self.link = node.value.or(node.cdata),
            "description" => self.description = node.value.or(node.cdata),
            "pubdate" => self.pub_date = node.value.or(node.cdata),
            _ => {}
        }
    }
}

fn parse_pub_date(pub_date: &str) -> Option<i64> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(pub_date.trim()) {
        return Some(dt.timestamp());
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(pub_date.trim()) {
        return Some(dt.timestamp());
    }
    None
}

fn is_ad_or_spam(title: &str, description: Option<&str>, config: &Config) -> bool {
    if !config.ad_filter_enabled {
        return false;
    }
    let title_lower = title.to_lowercase();
    for kw in &config.filter_keywords {
        let kw_lower = kw.to_lowercase();
        if title_lower.contains(&kw_lower) {
            return true;
        }
    }
    if let Some(desc) = description {
        let desc_lower = desc.to_lowercase();
        for kw in &config.filter_keywords {
            let kw_lower = kw.to_lowercase();
            if desc_lower.contains(&kw_lower) {
                return true;
            }
        }
    }
    false
}

pub async fn start_fetcher(
    db: Arc<Db>,
    _initial_config: Config,
    local_peer_id: libp2p::PeerId,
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
                    url: Box::leak(url.into_boxed_str()),
                    category: Box::leak(category.into_boxed_str()),
                    source_name: Box::leak(source_name.into_boxed_str()),
                });
            }
        }

        // Sort sources by URL to get a stable, identical order across all nodes
        let mut stable_sources = sources.clone();
        stable_sources.sort_by(|a, b| a.url.cmp(&b.url));

        // Shard the fetch load dynamically using modulo sharding if P2P load sharing is active
        let mut active_sources = Vec::new();
        for (idx, source) in stable_sources.iter().enumerate() {
            if config.p2p_load_sharing_enabled {
                let mut all_nodes = crate::p2p::ACTIVE_PEER_IDS.lock().unwrap().clone();
                all_nodes.push(local_peer_id);
                all_nodes.sort(); // Lexicographical sort for deterministic indexing

                let total_nodes = all_nodes.len();
                let my_idx = all_nodes
                    .iter()
                    .position(|id| id == &local_peer_id)
                    .unwrap_or(0);

                if idx % total_nodes != my_idx {
                    // Skip: assigned to another peer node
                    continue;
                }
            }
            active_sources.push(source.clone());
        }

        // Add randomized jitter (0 to 1000ms) after topology change to prevent spikes
        if config.p2p_load_sharing_enabled {
            let mut seed = Utc::now().timestamp_nanos_opt().unwrap_or(12345) as u64;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let jitter_ms = seed % 1000;
            sleep(Duration::from_millis(jitter_ms)).await;
        }

        // Shuffle active sources deterministically to interleave categories on this node
        let mut shuffled_sources = active_sources;
        let mut seed = 123456789u64;
        for i in (1..shuffled_sources.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (seed % (i as u64 + 1)) as usize;
            shuffled_sources.swap(i, j);
        }

        info!(
            "Starting P2P fetch cycle: crawling {}/{} feeds (Mode: {})",
            shuffled_sources.len(),
            sources.len(),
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
                    if !config.ai_search_prefix.is_empty() {
                        if let Some(pos) = final_url.find("?q=") {
                            let (base, query_part) = final_url.split_at(pos + 3);
                            let encoded_prefix = url_encode(&config.ai_search_prefix);
                            final_url = format!("{}{}%20{}", base, encoded_prefix, query_part);
                        }
                    }

                    let domain = get_domain(&final_url).unwrap_or("unknown").to_string();

                    // Per-host/domain Circuit Breaker check
                    {
                        let fail_map = failures.lock().unwrap();
                        if let Some(&count) = fail_map.get(&domain) {
                            if count >= 3 {
                                log::warn!(
                                    "Domain {} circuit breaker active. Skipping fetch.",
                                    domain
                                );
                                let latency = start_time.elapsed().as_millis() as u64;
                                let _ = db.update_feed_status(&url, &source_name, false, latency);
                                return;
                            }
                        }
                    }

                    // Per-host/domain Politeness Rate Limiting
                    let now_instant = Instant::now();
                    let delay_duration = {
                        let mut limits = DOMAIN_LIMITS.lock().unwrap();
                        let next_allowed = limits.entry(domain.clone()).or_insert(now_instant);
                        if *next_allowed > now_instant {
                            let delay = *next_allowed - now_instant;
                            *next_allowed = *next_allowed + Duration::from_millis(500);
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
                                if let (Some(title), Some(item_url)) = (item.title, item.link) {
                                    has_items = true;
                                    let description =
                                        item.description.map(|d| html2md::parse_html(&d));

                                    // Ad / Spam Filter
                                    if is_ad_or_spam(&title, description.as_deref(), &config) {
                                        log::info!("Filtered ad/spam article: {}", title);
                                        continue;
                                    }

                                    let pub_date_str = item.pub_date.unwrap_or_default();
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
                                            // Gossipsub Pub/Sub sync all newly scraped items to the P2P network
                                            for item in &items {
                                                crate::p2p::publish_news_item(item);
                                            }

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
                                                print!("\x07");
                                                let _ =
                                                    std::io::Write::flush(&mut std::io::stdout());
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
