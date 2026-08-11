//! Database module wrapping SQLite storage, thread-safe connection pooling, WAL mode, and news queries.

use crate::config::RetentionPolicy;
use anyhow::Result;
use chrono::{TimeZone, Utc};
use log::info;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::time::Duration;

/// Customizer for configuring internal r2d2 SQLite connections.
/// Applies pragmas for WAL mode, busy timeout, and memory mapping optimizations.
#[derive(Debug)]
pub struct SqliteCustomizer {
    pub busy_timeout: Duration,
}

impl r2d2::CustomizeConnection<Connection, rusqlite::Error> for SqliteCustomizer {
    /// Executes PRAGMA statements on connection acquisition to configure WAL and timeouts.
    fn on_acquire(&self, conn: &mut Connection) -> std::result::Result<(), rusqlite::Error> {
        conn.execute_batch(&format!(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA cache_size = -4000;
             PRAGMA temp_store = MEMORY;
             PRAGMA busy_timeout = {};",
            self.busy_timeout.as_millis()
        ))
    }
}

/// The primary database controller struct, maintaining connection pools and atomic state counters.
/// Features separate read and write pools to prevent reader starvation during heavy ingestion.
pub struct Db {
    read_pool: Pool<SqliteConnectionManager>,
    write_pool: Pool<SqliteConnectionManager>,
    /// A monotonic counter incremented on write operations. Used by the UI loop to invalidate caches.
    change_counter: Arc<AtomicU64>,
    pub next_fetch_timestamp: Arc<AtomicI64>,
    pub is_syncing: Arc<AtomicBool>,
    pub db_path: std::path::PathBuf,
}

/// Represents a single fetched news article in the database.
/// Contains both raw metadata and pre-formatted string fields to eliminate redundant UI formatting overhead.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NewsItem {
    pub title: String,
    pub source: String,
    pub category: String,
    pub url: String,
    pub description: Option<String>,
    pub timestamp: i64,
    pub formatted_time: String,
    pub formatted_source: String,
    pub read: bool,
}

impl Db {
    /// Initializes a new database connection pool and runs schema migrations.
    /// Sets up separate read/write pools, WAL mode, and FTS5 virtual tables.
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let db_path = path.as_ref().to_path_buf();

        let read_manager = SqliteConnectionManager::file(&db_path);
        let read_pool = Pool::builder()
            .max_size(8)
            .connection_customizer(Box::new(SqliteCustomizer {
                busy_timeout: Duration::from_secs(5),
            }))
            .build(read_manager)?;

        let write_manager = SqliteConnectionManager::file(&db_path);
        let write_pool = Pool::builder()
            .max_size(1) // Single writer to prevent SQLITE_BUSY locking contention
            .connection_customizer(Box::new(SqliteCustomizer {
                busy_timeout: Duration::from_secs(5),
            }))
            .build(write_manager)?;

        let write_conn = write_pool.get()?;
        let _ = write_conn.execute("PRAGMA auto_vacuum = INCREMENTAL;", []);

        write_conn.execute(
            "CREATE TABLE IF NOT EXISTS news (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                source TEXT NOT NULL,
                category TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                description TEXT,
                timestamp INTEGER NOT NULL,
                read INTEGER DEFAULT 0
            )",
            [],
        )?;

        // Safely add the column if it was created with an older schema
        let _ = write_conn.execute("ALTER TABLE news ADD COLUMN read INTEGER DEFAULT 0", []);

        // Run migration to trim titles/descriptions and replace empty titles (handling spaces, tabs, newlines, and carriage returns)
        // This is done BEFORE FTS5 virtual table & triggers exist, avoiding FTS5 corruption during early updates.
        let trim_chars = "char(10) || char(13) || ' ' || char(9)";
        let update_title_query = format!(
            "UPDATE news SET title = trim(title, {0}) WHERE title != trim(title, {0});",
            trim_chars
        );
        let replace_empty_title_query = format!(
            "UPDATE news SET title = 'No Title' WHERE trim(title, {}) = '';",
            trim_chars
        );
        let update_desc_query = format!(
            "UPDATE news SET description = trim(description, {0}) WHERE description != trim(description, {0});",
            trim_chars
        );

        write_conn.execute(&update_title_query, [])?;
        write_conn.execute(&replace_empty_title_query, [])?;
        write_conn.execute(&update_desc_query, [])?;

        // Setup FTS5 virtual table
        write_conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS news_fts USING fts5(
                title,
                description,
                content='news',
                content_rowid='id'
            )",
            [],
        )?;

        // Setup triggers to keep FTS5 synchronized with news table
        write_conn.execute(
            "CREATE TRIGGER IF NOT EXISTS news_ai AFTER INSERT ON news BEGIN
                -- TRIGGER: Automatically populates the FTS5 full-text search table immediately after a new article is inserted.
                INSERT INTO news_fts(rowid, title, description) VALUES (new.id, new.title, new.description);
            END",
            [],
        )?;

        write_conn.execute(
            "CREATE TRIGGER IF NOT EXISTS news_ad AFTER DELETE ON news BEGIN
                -- TRIGGER: Removes the corresponding FTS5 index row when an article is deleted from the main table.
                INSERT INTO news_fts(news_fts, rowid, title, description) VALUES('delete', old.id, old.title, old.description);
            END",
            [],
        )?;

        write_conn.execute(
            "CREATE TRIGGER IF NOT EXISTS news_au AFTER UPDATE ON news BEGIN
                -- TRIGGER: Maintains FTS5 index consistency by simulating a deletion followed by an insertion during updates.
                INSERT INTO news_fts(news_fts, rowid, title, description) VALUES('delete', old.id, old.title, old.description);
                INSERT INTO news_fts(rowid, title, description) VALUES (new.id, new.title, new.description);
            END",
            [],
        )?;

        write_conn.execute(
            "CREATE TABLE IF NOT EXISTS custom_sources (
                url TEXT PRIMARY KEY,
                category TEXT NOT NULL,
                source_name TEXT NOT NULL
            )",
            [],
        )?;

        write_conn.execute(
            "CREATE TABLE IF NOT EXISTS feed_status (
                url TEXT PRIMARY KEY,
                source_name TEXT NOT NULL,
                last_success INTEGER NOT NULL,
                last_fetch_time INTEGER NOT NULL,
                last_latency_ms INTEGER DEFAULT 0
            )",
            [],
        )?;

        // Alter table to add last_latency_ms if older DB exists
        let _ = write_conn.execute(
            "ALTER TABLE feed_status ADD COLUMN last_latency_ms INTEGER DEFAULT 0",
            [],
        );

        write_conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_timestamp ON news (timestamp)",
            [],
        )?;
        write_conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_category ON news (category)",
            [],
        )?;
        write_conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_category_timestamp ON news (category, timestamp)",
            [],
        )?;
        write_conn.execute("CREATE INDEX IF NOT EXISTS idx_source ON news (source)", [])?;

        // Rebuild FTS5 table index if empty but main table has items
        let count: i64 = write_conn.query_row("SELECT count(*) FROM news", [], |r| r.get(0))?;
        let fts_count: i64 =
            write_conn.query_row("SELECT count(*) FROM news_fts", [], |r| r.get(0))?;
        if count > 0 && fts_count == 0 {
            info!("FTS5 index empty. Rebuilding index from existing data...");
            write_conn.execute("INSERT INTO news_fts(news_fts) VALUES('rebuild')", [])?;
        }

        info!("Database initialized with connection pooling, FTS5 virtual table, and WAL triggers");

        Ok(Db {
            read_pool,
            write_pool,
            change_counter: Arc::new(AtomicU64::new(1)),
            next_fetch_timestamp: Arc::new(AtomicI64::new(0)),
            is_syncing: Arc::new(AtomicBool::new(false)),
            db_path,
        })
    }

    /// Returns the current change counter value used for cache invalidation.
    pub fn get_change_count(&self) -> u64 {
        self.change_counter.load(Ordering::Relaxed)
    }

    fn increment_change_counter(&self) {
        self.change_counter.fetch_add(1, Ordering::SeqCst);
    }

    /// Inserts multiple news items into the database within a single immediate transaction.
    /// Trims titles and descriptions, and avoids duplicates via URL uniqueness.
    pub fn insert_items(&self, items: &[NewsItem]) -> Result<usize> {
        let mut conn = self.write_pool.get()?;
        // SQLite permits only one write transaction at a time. Using IMMEDIATE mode prevents deadlock.
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let mut count = 0;

        {
            let mut stmt = tx.prepare_cached(
                "INSERT OR IGNORE INTO news (title, source, category, url, description, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;

            for item in items {
                let trimmed_title = item.title.trim();
                let title = if trimmed_title.is_empty() {
                    "No Title".to_string()
                } else {
                    trimmed_title.to_string()
                };

                let description = item.description.as_ref().and_then(|d| {
                    let td = d.trim();
                    if td.is_empty() {
                        None
                    } else {
                        Some(td.to_string())
                    }
                });

                let res = stmt.execute(params![
                    title,
                    item.source,
                    item.category,
                    item.url,
                    description,
                    item.timestamp,
                ])?;
                count += res;
            }
        }

        tx.commit()?;
        if count > 0 {
            self.increment_change_counter();
        }
        Ok(count)
    }

    /// Inserts a single news item into the database.
    #[allow(dead_code)]
    pub fn insert_item(&self, item: NewsItem) -> Result<usize> {
        self.insert_items(&[item])
    }

    /// Retrieves the latest news items, optionally filtered by category, search query, or highlight keywords.
    pub fn get_latest_items(
        &self,
        limit: usize,
        category: Option<&str>,
        search: Option<&str>,
        highlight_keywords: Option<&[String]>,
    ) -> Result<Vec<NewsItem>> {
        let conn = self.read_pool.get()?;

        let mut query = String::from(
            "SELECT title, source, category, url, description, timestamp, read FROM news WHERE 1=1",
        );
        let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();

        if let Some(cat) = category {
            query.push_str(" AND category = ?");
            params_vec.push(rusqlite::types::Value::Text(cat.to_string()));
        }

        if let Some(q) = search
            && !q.trim().is_empty()
        {
            let clean_q = q.trim();
            // SQLite FTS5 Match Query + LIKE fallback for instant character-by-character search
            let formatted_query = clean_q
                .split_whitespace()
                .map(|word| {
                    let sanitized = word.replace('"', "");
                    format!("\"{}\"*", sanitized)
                })
                .collect::<Vec<_>>()
                .join(" AND ");

            query.push_str(
                " AND (id IN (SELECT rowid FROM news_fts WHERE news_fts MATCH ?) OR title LIKE ? OR description LIKE ?)",
            );
            params_vec.push(rusqlite::types::Value::Text(formatted_query));
            let like_pattern = format!("%{}%", clean_q);
            params_vec.push(rusqlite::types::Value::Text(like_pattern.clone()));
            params_vec.push(rusqlite::types::Value::Text(like_pattern));
        }

        if let Some(kws) = highlight_keywords
            && !kws.is_empty()
        {
            let mut kw_clauses = Vec::new();
            for kw in kws {
                if !kw.is_empty() {
                    kw_clauses.push("(title LIKE ? OR description LIKE ?)".to_string());
                    let pattern = format!("%{}%", kw);
                    params_vec.push(rusqlite::types::Value::Text(pattern.clone()));
                    params_vec.push(rusqlite::types::Value::Text(pattern));
                }
            }
            if !kw_clauses.is_empty() {
                query.push_str(" AND (");
                query.push_str(&kw_clauses.join(" OR "));
                query.push(')');
            }
        }

        query.push_str(" ORDER BY timestamp DESC, id DESC LIMIT ?");
        params_vec.push(rusqlite::types::Value::Integer(limit as i64));

        let mut stmt = conn.prepare_cached(&query)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(params_vec))?;

        let mut items = Vec::new();
        while let Some(row) = rows.next()? {
            let timestamp: i64 = row.get(5)?;
            let source: String = row.get(1)?;
            let read_val: i32 = row.get(6)?;

            let datetime = Utc
                .timestamp_opt(timestamp, 0)
                .latest()
                .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());
            let offset = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
            let local_datetime = datetime.with_timezone(&offset);
            let formatted_time = local_datetime.format("%H:%M").to_string();
            let formatted_source = format!("[{}]", source);

            items.push(NewsItem {
                title: row.get(0)?,
                source,
                category: row.get(2)?,
                url: row.get(3)?,
                description: row.get(4)?,
                timestamp,
                formatted_time,
                formatted_source,
                read: read_val != 0,
            });
        }

        Ok(items)
    }

    /// Cleans up old news items based on the provided retention policy.
    /// Returns the number of items deleted.
    pub fn cleanup_old_data(&self, policy: &RetentionPolicy) -> Result<usize> {
        let conn = self.write_pool.get()?;
        let cutoff = Utc::now().timestamp() - (policy.as_seconds() as i64);
        let deleted = conn.execute("DELETE FROM news WHERE timestamp < ?1", params![cutoff])?;
        if deleted > 0 {
            info!("Cleaned up {} old records", deleted);
            self.increment_change_counter();
        }
        Ok(deleted)
    }

    /// Runs a database VACUUM operation to reclaim unused space and optimize fragmentation.
    pub fn vacuum(&self) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("PRAGMA incremental_vacuum(5000)", [])?;
        info!("Database incremental vacuum completed");
        Ok(())
    }

    /// Deletes all news items and rebuilds the FTS5 search index.
    pub fn clear_all_news(&self) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("DELETE FROM news", [])?;
        conn.execute("INSERT INTO news_fts(news_fts) VALUES('rebuild')", [])?;
        self.increment_change_counter();
        info!("All news and FTS5 indices cleared");
        Ok(())
    }

    /// Forces a WAL checkpoint to flush pending write-ahead log operations to the main database file.
    pub fn force_checkpoint(&self) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("PRAGMA wal_checkpoint(TRUNCATE)", [])?;
        info!("Database WAL checkpoint completed");
        Ok(())
    }

    /// Returns a tuple containing the total number of unread and read news items in the database.
    pub fn get_stats(&self) -> Result<(usize, usize)> {
        let conn = self.read_pool.get()?;
        let count: usize = conn.query_row("SELECT COUNT(*) FROM news", [], |r| r.get(0))?;
        let sources: usize =
            conn.query_row("SELECT COUNT(DISTINCT source) FROM news", [], |r| r.get(0))?;
        Ok((count, sources))
    }

    /// Updates the health and latency statistics for a specific feed URL after a fetch attempt.
    pub fn update_feed_status(
        &self,
        url: &str,
        source_name: &str,
        success: bool,
        latency_ms: u64,
    ) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("BEGIN IMMEDIATE TRANSACTION", [])?;
        {
            let mut stmt = conn.prepare_cached(
                "INSERT OR REPLACE INTO feed_status (url, source_name, last_success, last_fetch_time, last_latency_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)"
            )?;
            let success_val = if success { 1i64 } else { 0i64 };
            let now = Utc::now().timestamp();
            stmt.execute(params![
                url,
                source_name,
                success_val,
                now,
                latency_ms as i64
            ])?;
        }
        conn.execute("COMMIT TRANSACTION", [])?;
        Ok(())
    }

    /// Calculates overall feed health by returning the number of successful vs total fetch attempts.
    pub fn get_feed_health_stats(&self) -> Result<(usize, usize)> {
        let conn = self.read_pool.get()?;
        let mut stmt = conn
            .prepare_cached("SELECT COALESCE(SUM(last_success), 0), COUNT(*) FROM feed_status")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let healthy: i64 = row.get(0)?;
            let total: i64 = row.get(1)?;
            Ok((healthy as usize, total as usize))
        } else {
            Ok((0, 0))
        }
    }

    /// Calculates the current rate of incoming news items per minute and the total volume over the last 24 hours.
    pub fn get_ingestion_rate_stats(&self) -> Result<(f64, usize)> {
        let conn = self.read_pool.get()?;
        let cutoff = Utc::now().timestamp() - 86400; // 24 hours ago
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM news WHERE timestamp >= ?",
            params![cutoff],
            |r| r.get(0),
        )?;
        let rate = count as f64 / 24.0;
        Ok((rate, count as usize))
    }

    /// Fetches the titles of the most recent news items for quick display.
    pub fn get_recent_titles(&self, limit: usize) -> Result<Vec<String>> {
        let conn = self.read_pool.get()?;
        let mut stmt =
            conn.prepare_cached("SELECT title FROM news ORDER BY timestamp DESC LIMIT ?")?;
        let mut rows = stmt.query(params![limit as i64])?;
        let mut titles = Vec::new();
        while let Some(row) = rows.next()? {
            titles.push(row.get(0)?);
        }
        Ok(titles)
    }

    /// Groups and counts the total number of news items per category.
    pub fn get_category_counts(&self) -> Result<Vec<(String, usize)>> {
        let conn = self.read_pool.get()?;
        let mut stmt = conn.prepare_cached(
            "SELECT category, COUNT(*) as c FROM news GROUP BY category ORDER BY c DESC",
        )?;
        let mut rows = stmt.query([])?;
        let mut counts = Vec::new();
        while let Some(row) = rows.next()? {
            counts.push((row.get(0)?, row.get(1)?));
        }
        Ok(counts)
    }

    /// Identifies the most active news sources based on total published item count.
    pub fn get_top_sources(&self, limit: usize) -> Result<Vec<(String, usize)>> {
        let conn = self.read_pool.get()?;
        let mut stmt = conn.prepare_cached(
            "SELECT source, COUNT(*) as c FROM news GROUP BY source ORDER BY c DESC LIMIT ?",
        )?;
        let mut rows = stmt.query(params![limit as i64])?;
        let mut sources = Vec::new();
        while let Some(row) = rows.next()? {
            sources.push((row.get(0)?, row.get(1)?));
        }
        Ok(sources)
    }

    /// Returns the physical size of the main database file in bytes.
    pub fn get_db_size(&self) -> std::io::Result<u64> {
        let metadata = std::fs::metadata(&self.db_path)?;
        Ok(metadata.len())
    }

    #[allow(dead_code)]
    pub fn get_hourly_distribution(&self) -> Result<[usize; 24]> {
        let conn = self.read_pool.get()?;
        let mut stmt = conn.prepare_cached(
            "SELECT 
                CAST(strftime('%H', datetime(timestamp + 25200, 'unixepoch')) AS INTEGER) AS hr,
                COUNT(*)
             FROM news 
             GROUP BY hr",
        )?;
        let mut rows = stmt.query([])?;
        let mut dist = [0; 24];
        while let Some(row) = rows.next()? {
            let hr: usize = row.get(0).unwrap_or(0);
            let count: i64 = row.get(1).unwrap_or(0);
            if hr < 24 {
                dist[hr] = count as usize;
            }
        }
        Ok(dist)
    }

    /// Marks a specific news item (identified by URL) as read.
    pub fn mark_as_read(&self, url: &str) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("BEGIN IMMEDIATE TRANSACTION", [])?;
        {
            let mut stmt = conn.prepare_cached("UPDATE news SET read = 1 WHERE url = ?")?;
            stmt.execute(params![url])?;
        }
        conn.execute("COMMIT TRANSACTION", [])?;
        self.increment_change_counter();
        Ok(())
    }

    /// Marks all news items within a specific category (or entirely) as read.
    pub fn mark_all_as_read(&self, category: Option<&str>) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("BEGIN IMMEDIATE TRANSACTION", [])?;
        {
            if let Some(cat) = category {
                let mut stmt =
                    conn.prepare_cached("UPDATE news SET read = 1 WHERE category = ?")?;
                stmt.execute(params![cat])?;
            } else {
                let mut stmt = conn.prepare_cached("UPDATE news SET read = 1")?;
                stmt.execute([])?;
            }
        }
        conn.execute("COMMIT TRANSACTION", [])?;
        self.increment_change_counter();
        Ok(())
    }

    /// Searches unread news items for specified keywords using FTS5 and returns the match count per category.
    pub fn get_highlight_unread_counts(
        &self,
        keywords: &[String],
    ) -> Result<std::collections::HashMap<String, usize>> {
        let conn = self.read_pool.get()?;
        let mut counts = std::collections::HashMap::new();
        if keywords.is_empty() {
            return Ok(counts);
        }

        let fts_query = keywords
            .iter()
            .filter(|kw| !kw.is_empty())
            .map(|kw| format!("\"{}\"", kw.replace('\"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" OR ");

        if fts_query.is_empty() {
            return Ok(counts);
        }

        let mut stmt = conn.prepare_cached(
            "SELECT news.category, COUNT(*) FROM news \
             INNER JOIN news_fts ON news.id = news_fts.rowid \
             WHERE news.read = 0 AND news_fts MATCH ? \
             GROUP BY news.category",
        )?;
        let mut rows = stmt.query(params![fts_query])?;

        while let Some(row) = rows.next()? {
            let category: String = row.get(0)?;
            let count: i64 = row.get(1)?;
            counts.insert(category, count as usize);
        }

        Ok(counts)
    }

    /// Calculates the average network fetch latency across all successful feed sources.
    pub fn get_average_latency(&self) -> Result<u64> {
        let conn = self.read_pool.get()?;
        let avg: Option<f64> = conn.query_row(
            "SELECT AVG(last_latency_ms) FROM feed_status WHERE last_latency_ms > 0",
            [],
            |r| r.get(0),
        )?;
        Ok(avg.unwrap_or(0.0) as u64)
    }

    /// Inserts or replaces a custom RSS feed source configuration.
    pub fn insert_custom_source(&self, url: &str, category: &str, name: &str) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("BEGIN IMMEDIATE TRANSACTION", [])?;
        {
            let mut stmt = conn.prepare_cached(
                "INSERT OR REPLACE INTO custom_sources (url, category, source_name) VALUES (?, ?, ?)"
            )?;
            stmt.execute(params![url, category, name])?;
        }
        conn.execute("COMMIT TRANSACTION", [])?;
        self.increment_change_counter();
        Ok(())
    }

    /// Deletes a custom RSS feed source by its URL.
    pub fn delete_custom_source(&self, url: &str) -> Result<()> {
        let conn = self.write_pool.get()?;
        conn.execute("BEGIN IMMEDIATE TRANSACTION", [])?;
        {
            let mut stmt = conn.prepare_cached("DELETE FROM custom_sources WHERE url = ?")?;
            stmt.execute(params![url])?;
        }
        conn.execute("COMMIT TRANSACTION", [])?;
        self.increment_change_counter();
        Ok(())
    }

    /// Retrieves all custom RSS feed sources configured by the user.
    pub fn get_custom_sources(&self) -> Result<Vec<(String, String, String)>> {
        let conn = self.read_pool.get()?;
        let mut stmt =
            conn.prepare_cached("SELECT url, category, source_name FROM custom_sources")?;
        let mut rows = stmt.query([])?;
        let mut list = Vec::new();
        while let Some(row) = rows.next()? {
            list.push((row.get(0)?, row.get(1)?, row.get(2)?));
        }
        Ok(list)
    }
}

impl Drop for Db {
    fn drop(&mut self) {
        if let Ok(conn) = self.write_pool.get() {
            log::info!("Running database self-optimization (PRAGMA optimize)...");
            let _ = conn.execute("PRAGMA optimize", []);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_database_trim_sanitization() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_news.db");
        let db = Db::new(&db_path).expect("Failed to open db");

        let items = vec![
            NewsItem {
                url: "https://example.com/item1".to_string(),
                title: " \n  Clean Title  \n ".to_string(),
                description: Some(" \n  Clean Description  \n ".to_string()),
                category: "test".to_string(),
                timestamp: 1234567890,
                source: "Test Source".to_string(),
                formatted_time: String::new(),
                formatted_source: String::new(),
                read: false,
            },
            NewsItem {
                url: "https://example.com/item2".to_string(),
                title: "  ".to_string(),
                description: Some(" \t ".to_string()),
                category: "test".to_string(),
                timestamp: 1234567890,
                source: "Test Source".to_string(),
                formatted_time: String::new(),
                formatted_source: String::new(),
                read: false,
            },
        ];

        let inserted = db.insert_items(&items).expect("Failed to insert");
        assert_eq!(inserted, 2);

        let read_items = db
            .get_latest_items(10, None, None, None)
            .expect("Failed to query");
        assert_eq!(read_items.len(), 2);

        // Find items by URL
        let item1 = read_items
            .iter()
            .find(|i| i.url == "https://example.com/item1")
            .unwrap();
        assert_eq!(item1.title, "Clean Title");
        assert_eq!(item1.description, Some("Clean Description".to_string()));

        let item2 = read_items
            .iter()
            .find(|i| i.url == "https://example.com/item2")
            .unwrap();
        assert_eq!(item2.title, "No Title");
        assert_eq!(item2.description, None);
    }

    #[test]
    fn test_database_startup_migration() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_migration.db");

        // Setup initial dirty data directly using a direct connection
        {
            let conn = rusqlite::Connection::open(&db_path).expect("Failed to open raw connection");
            conn.execute(
                "CREATE TABLE IF NOT EXISTS news (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    source TEXT NOT NULL,
                    category TEXT NOT NULL,
                    url TEXT NOT NULL UNIQUE,
                    description TEXT,
                    timestamp INTEGER NOT NULL,
                    read INTEGER DEFAULT 0
                )",
                [],
            )
            .unwrap();

            conn.execute(
                "INSERT INTO news (title, source, category, url, description, timestamp)
                 VALUES (' \n  Untrimmed Title \n  ', 'Source', 'cat', 'url-dirty', ' \n Untrimmed Desc ', 123456)",
                [],
            ).unwrap();
        }

        // Open via Db::new which triggers the migration
        let db = Db::new(&db_path).expect("Failed to open db");
        let items = db
            .get_latest_items(10, None, None, None)
            .expect("Failed to query");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Untrimmed Title");
        assert_eq!(items[0].description, Some("Untrimmed Desc".to_string()));
    }

    #[test]
    fn test_db_custom_sources_crud() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_custom.db");
        let db = Db::new(&db_path).expect("Failed to open db");

        assert!(db.get_custom_sources().unwrap().is_empty());

        db.insert_custom_source("https://custom.com/rss", "Tech", "Custom News").unwrap();
        let sources = db.get_custom_sources().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].0, "https://custom.com/rss");
        assert_eq!(sources[0].1, "Tech");
        assert_eq!(sources[0].2, "Custom News");

        db.delete_custom_source("https://custom.com/rss").unwrap();
        assert!(db.get_custom_sources().unwrap().is_empty());
    }

    #[test]
    fn test_db_mark_as_read_and_counts() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_read.db");
        let db = Db::new(&db_path).expect("Failed to open db");

        let item1 = NewsItem {
            url: "https://example.com/item1".to_string(),
            title: "Urgent AI Security Vulnerability".to_string(),
            description: None,
            category: "Tech".to_string(),
            timestamp: 1700000000,
            source: "Source 1".to_string(),
            formatted_time: "12:00".to_string(),
            formatted_source: "[Source 1]".to_string(),
            read: false,
        };
        db.insert_items(&[item1]).unwrap();

        let unread_map = db.get_highlight_unread_counts(&["AI".to_string()]).unwrap();
        assert_eq!(*unread_map.get("Tech").unwrap_or(&0), 1);

        db.mark_as_read("https://example.com/item1").unwrap();
        let items = db.get_latest_items(10, None, None, None).unwrap();
        assert!(items[0].read);

        let unread_map_after = db.get_highlight_unread_counts(&["AI".to_string()]).unwrap();
        assert_eq!(*unread_map_after.get("Tech").unwrap_or(&0), 0);
    }

    #[test]
    fn test_db_stats_and_health() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_stats.db");
        let db = Db::new(&db_path).expect("Failed to open db");

        let item = NewsItem {
            url: "https://example.com/stat-item".to_string(),
            title: "Market Analysis 2026".to_string(),
            description: None,
            category: "Economy".to_string(),
            timestamp: 1700000000,
            source: "Financial Times".to_string(),
            formatted_time: "12:00".to_string(),
            formatted_source: "[FT]".to_string(),
            read: false,
        };
        db.insert_items(&[item]).unwrap();

        let stats = db.get_stats().unwrap();
        assert_eq!(stats.0, 1);

        let cat_counts = db.get_category_counts().unwrap();
        assert!(!cat_counts.is_empty());

        let top_sources = db.get_top_sources(5).unwrap();
        assert_eq!(top_sources.len(), 1);

        let (healthy, total) = db.get_feed_health_stats().unwrap();
        let _ = (healthy, total);

        let titles = db.get_recent_titles(10).unwrap();
        assert_eq!(titles.len(), 1);
        assert_eq!(titles[0], "Market Analysis 2026");
    }

    #[test]
    fn test_db_retention_and_clear() {
        let tmp_dir = tempdir().expect("Failed to create temp dir");
        let db_path = tmp_dir.path().join("test_clear.db");
        let db = Db::new(&db_path).expect("Failed to open db");

        let item = NewsItem {
            url: "https://example.com/old-item".to_string(),
            title: "Old News".to_string(),
            description: None,
            category: "General".to_string(),
            timestamp: 1000, // Very old timestamp
            source: "Old Source".to_string(),
            formatted_time: "00:00".to_string(),
            formatted_source: "[Old]".to_string(),
            read: false,
        };
        db.insert_items(&[item]).unwrap();

        db.cleanup_old_data(&RetentionPolicy::Hourly).unwrap();
        let items_after_cleanup = db.get_latest_items(10, None, None, None).unwrap();
        assert!(items_after_cleanup.is_empty());

        db.clear_all_news().unwrap();
        db.vacuum().unwrap();
    }
}
