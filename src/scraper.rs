//! HTML web page scraper and HTTP article fetcher module.

use anyhow::{Result, anyhow};

use lazy_static::lazy_static;

lazy_static! {
    pub static ref REQWEST_CLIENT: reqwest::Client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap();
}

/// A utility struct for fetching and parsing raw web content asynchronously.
/// Uses a lazily-initialized shared `reqwest::Client` with a timeout and mocked User-Agent.
pub struct Scraper;

impl Scraper {
    /// Fetches the raw byte content of a given URL with exponential backoff retries.
    /// Returns the raw bytes and the latency in milliseconds if successful.
    pub async fn fetch_raw(url: &str) -> Result<(Vec<u8>, u64)> {
        // Retry mechanism: Attempt the network request up to 3 times
        let max_attempts = 3;
        let mut delay = std::time::Duration::from_millis(500);
        let start = std::time::Instant::now();

        for attempt in 1..=max_attempts {
            match REQWEST_CLIENT.get(url).send().await {
                Ok(resp) => {
                    if resp.status().is_success() {
                        match resp.bytes().await {
                            Ok(bytes) => {
                                // Record total network latency across possible retries
                                let latency = start.elapsed().as_millis() as u64;
                                return Ok((bytes.to_vec(), latency));
                            }
                            Err(e) => {
                                if attempt == max_attempts {
                                    return Err(anyhow!("Failed to read response bytes: {}", e));
                                }
                            }
                        }
                    } else if attempt == max_attempts {
                        return Err(anyhow!("HTTP error status: {}", resp.status()));
                    }
                }
                Err(e) => {
                    if attempt == max_attempts {
                        return Err(anyhow!("Network error or invalid domain: {}", e));
                    }
                }
            }
            // Exponential backoff: Wait before the next attempt, doubling the delay each time
            tokio::time::sleep(delay).await;
            delay *= 2;
        }
        Err(anyhow!("Failed after maximum retry attempts"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_scraper_invalid_url() {
        let res = Scraper::fetch_raw("http://127.0.0.1:59999/non_existent_path").await;
        assert!(res.is_err());
    }
}
