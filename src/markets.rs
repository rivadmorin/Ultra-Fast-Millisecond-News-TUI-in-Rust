use serde::Deserialize;
use anyhow::Result;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct CryptoPrice {
    pub symbol: String,
    pub name: String,
    #[serde(rename = "current_price")]
    pub price_usd: f64,
    #[serde(rename = "price_change_percentage_24h")]
    pub change_24h: f64,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct StockIndex {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: f64,
}

#[derive(Debug, Clone)]
pub struct PredictionMarket {
    pub title: String,
    pub probability: f64,
}

pub async fn fetch_cryptos() -> Result<Vec<CryptoPrice>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let res = client.get("https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&ids=bitcoin,ethereum,solana&order=market_cap_desc")
        .header("Accept", "application/json")
        .header("User-Agent", "live-news-tui")
        .send()
        .await?
        .json::<Vec<CryptoPrice>>()
        .await?;
    Ok(res)
}

pub async fn fetch_stocks() -> Result<Vec<StockIndex>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let mut indices = Vec::new();
    let symbols = [("^GSPC", "S&P 500"), ("^DJI", "Dow Jones"), ("^JKSE", "IHSG")];
    for (symbol, name) in symbols {
        let url = format!("https://query1.finance.yahoo.com/v8/finance/chart/{}", symbol);
        if let Ok(resp) = client.get(&url).header("User-Agent", "Mozilla/5.0").send().await {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(result) = json.get("chart").and_then(|c| c.get("result")).and_then(|r| r.get(0)) {
                    let meta = &result["meta"];
                    let price = meta["regularMarketPrice"].as_f64().unwrap_or(0.0);
                    let prev_close = meta["previousClose"].as_f64().unwrap_or(price);
                    let change = if prev_close != 0.0 { ((price - prev_close) / prev_close) * 100.0 } else { 0.0 };
                    indices.push(StockIndex { symbol: symbol.to_string(), name: name.to_string(), price, change_pct: change });
                }
            }
        }
    }
    Ok(indices)
}

#[derive(Debug, Clone, Deserialize)]
struct PolymarketRawItem {
    pub question: String,
    #[serde(rename = "outcomePrices")]
    pub outcome_prices: Option<String>,
}

pub async fn fetch_polymarkets() -> Result<Vec<PredictionMarket>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let url = "https://gamma-api.polymarket.com/markets?tag_id=100265&limit=5&closed=false&active=true";
    let res = client.get(url)
        .header("User-Agent", "live-news-tui")
        .send()
        .await?
        .json::<Vec<PolymarketRawItem>>()
        .await?;

    let mut list = Vec::new();
    for r in res {
        if r.question.is_empty() {
            continue;
        }
        let mut prob = 0.5;
        if let Some(prices_str) = r.outcome_prices {
            if let Ok(prices) = serde_json::from_str::<Vec<String>>(&prices_str) {
                if let Some(first_price) = prices.first() {
                    if let Ok(p) = first_price.parse::<f64>() {
                        prob = p;
                    }
                }
            }
        }
        list.push(PredictionMarket {
            title: r.question,
            probability: prob,
        });
    }
    Ok(list)
}
