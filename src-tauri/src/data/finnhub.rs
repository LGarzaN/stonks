use crate::models::{BoxError, Currency, Quote};
use std::env;
use serde;

use chrono::Utc;
use reqwest;
use tracing::info;

#[derive(serde::Deserialize)]
struct FinnhubQuote {
    c: f64,
}

pub async fn get_stock_price(ticker: &str) -> Result<Quote, BoxError> {
    let api_key = env::var("FINNHUB_API_KEY")?;
    info!(ticker, "Calling Finnhub");

    let quote: FinnhubQuote = reqwest::Client::new()
        .get("https://finnhub.io/api/v1/quote")
        .header("X-Finnhub-Token", &api_key)
        .query(&[("symbol", ticker)])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(Quote {
        ticker: String::from(ticker),
        price_cents: (quote.c * 100.0).round() as i64,
        fetched_at: Utc::now(),
        currency: Currency::Usd
    })
}
