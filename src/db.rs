use crate::config::RetentionPolicy;
use chrono::{TimeZone, Utc};
use log::info;
use rusqlite::{Connection, Result, params};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub struct Db {
    read_conn: Mutex<Connection>,
    write_conn: Mutex<Connection>,
    change_counter: Arc<AtomicU64>,
    pub next_fetch_timestamp: Arc<AtomicI64>,
    pub is_syncing: Arc<AtomicBool>,
    pub db_path: std::path::PathBuf,
}

#[derive(Debug, Clone)]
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
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let db_path = path.as_ref().to_path_buf();
        
        let read_conn = Connection::open(&db_path)?;
        read_conn.pragma_update(None, "journal_mode", "WAL")?;
        read_conn.pragma_update(None, "synchronous", "NORMAL")?;
        read_conn.pragma_update(None, "cache_size", -4000)?; // 4MB cache
        read_conn.pragma_update(None, "temp_store", "MEMORY")?;
        read_conn.pragma_update(None, "busy_timeout", 5000)?;

        let write_conn = Connection::open(&db_path)?;
        write_conn.pragma_update(None, "journal_mode", "WAL")?;
        write_conn.pragma_update(None, "synchronous", "NORMAL")?;
        write_conn.pragma_update(None, "cache_size", -4000)?; // 4MB cache
        write_conn.pragma_update(None, "temp_store", "MEMORY")?;
        write_conn.pragma_update(None, "busy_timeout", 5000)?;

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
                last_fetch_time INTEGER NOT NULL
            )",
            [],
        )?;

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

        info!("Database initialized with separate read/write connections and performance optimizations");

        Ok(Db {
            read_conn: Mutex::new(read_conn),
            write_conn: Mutex::new(write_conn),
            change_counter: Arc::new(AtomicU64::new(1)),
            next_fetch_timestamp: Arc::new(AtomicI64::new(0)),
            is_syncing: Arc::new(AtomicBool::new(false)),
            db_path,
        })
    }

    pub fn get_change_count(&self) -> u64 {
        self.change_counter.load(Ordering::Relaxed)
    }

    fn increment_change_counter(&self) {
        self.change_counter.fetch_add(1, Ordering::SeqCst);
    }

    pub fn insert_items(&self, items: &[NewsItem]) -> Result<usize> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        let mut count = 0;

        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO news (title, source, category, url, description, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;

            for item in items {
                let res = stmt.execute(params![
                    item.title,
                    item.source,
                    item.category,
                    item.url,
                    item.description,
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

    pub fn get_latest_items(
        &self,
        limit: usize,
        category: Option<&str>,
        search: Option<&str>,
        highlight_keywords: Option<&[String]>,
    ) -> Result<Vec<NewsItem>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());

        let mut query = String::from(
            "SELECT title, source, category, url, description, timestamp, read FROM news WHERE 1=1",
        );
        let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();

        if let Some(cat) = category {
            query.push_str(" AND category = ?");
            params_vec.push(rusqlite::types::Value::Text(cat.to_string()));
        }

        if let Some(q) = search {
            query.push_str(" AND (title LIKE ? OR description LIKE ?)");
            let pattern = format!("%{}%", q);
            params_vec.push(rusqlite::types::Value::Text(pattern.clone()));
            params_vec.push(rusqlite::types::Value::Text(pattern));
        }

        if let Some(kws) = highlight_keywords {
            if !kws.is_empty() {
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
                    query.push_str(")");
                }
            }
        }

        query.push_str(" ORDER BY timestamp DESC, id DESC LIMIT ?");
        params_vec.push(rusqlite::types::Value::Integer(limit as i64));

        let mut stmt = conn.prepare(&query)?;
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

    pub fn cleanup_old_data(&self, policy: &RetentionPolicy) -> Result<usize> {
        let conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let cutoff = Utc::now().timestamp() - (policy.as_seconds() as i64);
        let deleted = conn.execute("DELETE FROM news WHERE timestamp < ?1", params![cutoff])?;
        if deleted > 0 {
            info!("Cleaned up {} old records", deleted);
            self.increment_change_counter();
        }
        Ok(deleted)
    }

    pub fn vacuum(&self) -> Result<()> {
        let conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute("VACUUM", [])?;
        info!("Database vacuumed");
        Ok(())
    }

    pub fn get_stats(&self) -> Result<(usize, usize)> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let count: usize = conn.query_row("SELECT COUNT(*) FROM news", [], |r| r.get(0))?;
        let sources: usize =
            conn.query_row("SELECT COUNT(DISTINCT source) FROM news", [], |r| r.get(0))?;
        Ok((count, sources))
    }

    pub fn update_feed_status(&self, url: &str, source_name: &str, success: bool) -> Result<()> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO feed_status (url, source_name, last_success, last_fetch_time)
                 VALUES (?1, ?2, ?3, ?4)"
            )?;
            let success_val = if success { 1i64 } else { 0i64 };
            let now = Utc::now().timestamp();
            stmt.execute(params![url, source_name, success_val, now])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn get_feed_health_stats(&self) -> Result<(usize, usize)> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT COALESCE(SUM(last_success), 0), COUNT(*) FROM feed_status")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let healthy: i64 = row.get(0)?;
            let total: i64 = row.get(1)?;
            Ok((healthy as usize, total as usize))
        } else {
            Ok((0, 0))
        }
    }

    pub fn get_ingestion_rate_stats(&self) -> Result<(f64, usize)> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let cutoff = Utc::now().timestamp() - 86400; // 24 hours ago
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM news WHERE timestamp >= ?",
            params![cutoff],
            |r| r.get(0)
        )?;
        let rate = count as f64 / 24.0;
        Ok((rate, count as usize))
    }

    pub fn get_recent_titles(&self, limit: usize) -> Result<Vec<String>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT title FROM news ORDER BY timestamp DESC LIMIT ?")?;
        let mut rows = stmt.query(params![limit as i64])?;
        let mut titles = Vec::new();
        while let Some(row) = rows.next()? {
            titles.push(row.get(0)?);
        }
        Ok(titles)
    }

    pub fn get_category_counts(&self) -> Result<Vec<(String, usize)>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT category, COUNT(*) as c FROM news GROUP BY category ORDER BY c DESC")?;
        let mut rows = stmt.query([])?;
        let mut counts = Vec::new();
        while let Some(row) = rows.next()? {
            counts.push((row.get(0)?, row.get(1)?));
        }
        Ok(counts)
    }

    pub fn get_top_sources(&self, limit: usize) -> Result<Vec<(String, usize)>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT source, COUNT(*) as c FROM news GROUP BY source ORDER BY c DESC LIMIT ?")?;
        let mut rows = stmt.query(params![limit as i64])?;
        let mut sources = Vec::new();
        while let Some(row) = rows.next()? {
            sources.push((row.get(0)?, row.get(1)?));
        }
        Ok(sources)
    }



    pub fn get_db_size(&self) -> std::io::Result<u64> {
        let metadata = std::fs::metadata(&self.db_path)?;
        Ok(metadata.len())
    }

    pub fn get_hourly_distribution(&self) -> Result<[usize; 4]> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare(
            "SELECT 
                SUM(CASE WHEN CAST(strftime('%H', datetime(timestamp + 25200, 'unixepoch')) AS INTEGER) BETWEEN 0 AND 5 THEN 1 ELSE 0 END),
                SUM(CASE WHEN CAST(strftime('%H', datetime(timestamp + 25200, 'unixepoch')) AS INTEGER) BETWEEN 6 AND 11 THEN 1 ELSE 0 END),
                SUM(CASE WHEN CAST(strftime('%H', datetime(timestamp + 25200, 'unixepoch')) AS INTEGER) BETWEEN 12 AND 17 THEN 1 ELSE 0 END),
                SUM(CASE WHEN CAST(strftime('%H', datetime(timestamp + 25200, 'unixepoch')) AS INTEGER) BETWEEN 18 AND 23 THEN 1 ELSE 0 END)
            FROM news"
        )?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let h0_5: i64 = row.get(0).unwrap_or(0);
            let h6_11: i64 = row.get(1).unwrap_or(0);
            let h12_17: i64 = row.get(2).unwrap_or(0);
            let h18_23: i64 = row.get(3).unwrap_or(0);
            Ok([h0_5 as usize, h6_11 as usize, h12_17 as usize, h18_23 as usize])
        } else {
            Ok([0, 0, 0, 0])
        }
    }

    pub fn mark_as_read(&self, url: &str) -> Result<()> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE news SET read = 1 WHERE url = ?")?;
            stmt.execute(params![url])?;
        }
        tx.commit()?;
        self.increment_change_counter();
        Ok(())
    }

    pub fn mark_all_as_read(&self, category: Option<&str>) -> Result<()> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        {
            if let Some(cat) = category {
                let mut stmt = tx.prepare("UPDATE news SET read = 1 WHERE category = ?")?;
                stmt.execute(params![cat])?;
            } else {
                let mut stmt = tx.prepare("UPDATE news SET read = 1")?;
                stmt.execute([])?;
            }
        }
        tx.commit()?;
        self.increment_change_counter();
        Ok(())
    }

    pub fn get_highlight_unread_counts(&self, keywords: &[String]) -> Result<std::collections::HashMap<String, usize>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut counts = std::collections::HashMap::new();
        if keywords.is_empty() {
            return Ok(counts);
        }

        let mut stmt = conn.prepare("SELECT category, title, description FROM news WHERE read = 0")?;
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            let category: String = row.get(0)?;
            let title: String = row.get(1)?;
            let desc: Option<String> = row.get(2)?;
            let text = format!("{} {}", title, desc.unwrap_or_default()).to_lowercase();

            let matches = keywords.iter().any(|kw| {
                if kw.is_empty() {
                    false
                } else {
                    text.contains(&kw.to_lowercase())
                }
            });

            if matches {
                *counts.entry(category).or_insert(0) += 1;
            }
        }

        Ok(counts)
    }

    pub fn insert_custom_source(&self, url: &str, category: &str, name: &str) -> Result<()> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO custom_sources (url, category, source_name) VALUES (?, ?, ?)"
            )?;
            stmt.execute(params![url, category, name])?;
        }
        tx.commit()?;
        self.increment_change_counter();
        Ok(())
    }

    pub fn delete_custom_source(&self, url: &str) -> Result<()> {
        let mut conn = self.write_conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare("DELETE FROM custom_sources WHERE url = ?")?;
            stmt.execute(params![url])?;
        }
        tx.commit()?;
        self.increment_change_counter();
        Ok(())
    }

    pub fn get_custom_sources(&self) -> Result<Vec<(String, String, String)>> {
        let conn = self.read_conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare("SELECT url, category, source_name FROM custom_sources")?;
        let mut rows = stmt.query([])?;
        let mut list = Vec::new();
        while let Some(row) = rows.next()? {
            list.push((row.get(0)?, row.get(1)?, row.get(2)?));
        }
        Ok(list)
    }
}
