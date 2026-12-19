use chrono::{TimeDelta, Utc};
use rusqlite::Connection;
use tauri::async_runtime::Mutex;

use crate::{data::{db::{get_quote, store_quote}, finnhub::get_stock_price}, models::{BoxError, Quote}};

const MAX_CACHE_TIME_SECONDS: i64 = 30;

/// Takes the mutex rather than a `&Connection`: `Connection` isn't `Sync`, so a
/// `&Connection` held across an `.await` would make this future `!Send` (which
/// Tauri commands require). The lock is only held for the DB calls, never
/// while waiting on Finnhub.
pub async fn get_prices(conn: &Mutex<Connection>, tickers: Vec<String>) -> Result<Vec<Quote>, BoxError> {
    let mut res: Vec<Quote> = Vec::with_capacity(tickers.len());

    for ticker in tickers {
        // Lock guard is a temporary, dropped at the end of this statement.
        let cached = get_quote(&*conn.lock().await, &ticker);

        let quote = match cached {
            // Fresh cached quote.
            Ok(q) if Utc::now() - q.fetched_at <= TimeDelta::seconds(MAX_CACHE_TIME_SECONDS) => q,
            // Stale or not found: call Finnhub and cache the result.
            _ => {
                let quote = get_stock_price(&ticker).await?;
                store_quote(&*conn.lock().await, &quote)?;
                quote
            }
        };
        res.push(quote);
    }
    Ok(res)
}
