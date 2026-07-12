use crate::config::Config;
use crate::db::{Db, NewsItem};
use crate::scraper::Scraper;
use crate::sources::get_sources;
use chrono::{Datelike, TimeZone, Timelike, Utc};
use log::{error, info};
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::time::{Duration, sleep};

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

pub async fn start_fetcher(db: Arc<Db>, _initial_config: Config) {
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

        // Shuffle sources deterministically to interleave categories on each cycle
        let mut shuffled_sources = sources.clone();
        let mut seed = 123456789u64;
        for i in (1..shuffled_sources.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let j = (seed % (i as u64 + 1)) as usize;
            shuffled_sources.swap(i, j);
        }

        info!(
            "Starting stealthy fetch cycle for {} sources (Mode: {})",
            shuffled_sources.len(),
            if is_active { "Active" } else { "Idle" }
        );

        db.is_syncing.store(true, Ordering::Relaxed);

        use futures::stream::{self, StreamExt};
        let db_ref = &db;
        let config_ref = &config;
        let consecutive_errors = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let skip_remaining = Arc::new(std::sync::atomic::AtomicBool::new(false));

        stream::iter(shuffled_sources)
            .map(|source| {
                let db = Arc::clone(db_ref);
                let url = source.url.to_string();
                let source_name = source.source_name.to_string();
                let category = source.category.to_string();
                let config = config_ref.clone();
                let consec_errs = Arc::clone(&consecutive_errors);
                let skip = Arc::clone(&skip_remaining);

                async move {
                    if skip.load(Ordering::Relaxed) {
                        return;
                    }

                    let mut final_url = url.clone();
                    if category == "AI" && !config.ai_search_prefix.is_empty() {
                        if let Some(pos) = final_url.find("?q=") {
                            let (base, query_part) = final_url.split_at(pos + 3);
                            let encoded_prefix = url_encode(&config.ai_search_prefix);
                            final_url = format!("{}{}%20{}", base, encoded_prefix, query_part);
                        }
                    }

                    let fetch_result = tokio::task::spawn_blocking(move || Scraper::fetch_raw(&final_url)).await;

                    let mut fetch_success = false;

                    match fetch_result {
                        Ok(Ok(bytes)) => {
                            let cursor = Cursor::new(bytes);
                            match feed_rs::parser::parse(cursor) {
                                Ok(feed) => {
                                    fetch_success = true;
                                    consec_errs.store(0, Ordering::Relaxed);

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

                                        let description =
                                            entry.summary.map(|s| html2md::parse_html(&s.content));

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
                                                .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());
                                            let offset = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
                                            let local_datetime = datetime.with_timezone(&offset);
                                            let formatted_time = local_datetime.format("%H:%M").to_string();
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
                                        match db.insert_items(&items) {
                                            Err(e) => {
                                                error!("Failed to insert items from {}: {}", source_name, e);
                                            }
                                            Ok(count) => {
                                                info!("Successfully fetched and inserted {} items from {}", items.len(), source_name);
                                                if count > 0 {
                                                    let has_highlight = items.iter().any(|item| {
                                                        config.highlight_keywords.iter().any(|kw| {
                                                            !kw.is_empty() && (item.title.to_lowercase().contains(&kw.to_lowercase())
                                                                || item.description.as_ref().map(|d| d.to_lowercase().contains(&kw.to_lowercase())).unwrap_or(false))
                                                        })
                                                    });
                                                    if has_highlight {
                                                        print!("\x07");
                                                        let _ = std::io::Write::flush(&mut std::io::stdout());
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    error!("Failed to parse feed {}: {}", source_name, e);
                                }
                            }
                        }
                        Ok(Err(e)) => {
                            error!("Failed to fetch source {}: {}", source_name, e);
                            let prev_errs = consec_errs.fetch_add(1, Ordering::Relaxed);
                            if prev_errs + 1 >= 5 {
                                log::warn!("Total of 5 consecutive network errors detected. Circuit breaker triggered: skipping remaining fetches in this cycle.");
                                skip.store(true, Ordering::Relaxed);
                            }
                        }
                        Err(e) => {
                            error!("Task join error or panic for {}: {}", source_name, e);
                            let prev_errs = consec_errs.fetch_add(1, Ordering::Relaxed);
                            if prev_errs + 1 >= 5 {
                                skip.store(true, Ordering::Relaxed);
                            }
                        }
                    }

                    let _ = db.update_feed_status(&url, &source_name, fetch_success);
                }
            })
            .buffer_unordered(config.worker_threads)
            .collect::<Vec<_>>()
            .await;

        db.is_syncing.store(false, Ordering::Relaxed);

        let sleep_start_time = Utc::now().timestamp();
        db.next_fetch_timestamp
            .store(sleep_start_time + interval_secs as i64, Ordering::Relaxed);

        sleep(Duration::from_secs(interval_secs)).await;
    }
}
