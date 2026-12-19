use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use crate::models::{BoxError, Currency, Quote};

pub fn get_quote(conn: &Connection, ticker: &str) -> Result<Quote, BoxError> {
    let row = conn
        .query_row(
            "SELECT price_cents, fetched_at, currency FROM quotes WHERE ticker = ?1 ORDER BY fetched_at DESC LIMIT 1",
            [ticker],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
        )
        .optional()?;

    let Some((price_cents, fetched_at_text, currency)) = row else {
        return Err(format!("No Quote for ticker '{ticker}'").into());
    };

    let fetched_at = DateTime::parse_from_rfc3339(&fetched_at_text)?.with_timezone(&Utc);

    Ok(Quote {
        ticker: ticker.to_string(),
        price_cents,
        fetched_at,
        currency: currency.parse::<Currency>()?,
    })
}

pub fn store_quote(conn: &Connection, quote: &Quote) -> Result<(), BoxError> {
    conn.execute(
        "INSERT INTO Quotes (ticker, price_cents, fetched_at, currency) 
         VALUES (?, ?, ?, ?)",
        params![
            quote.ticker,
            quote.price_cents,
            quote.fetched_at.to_rfc3339(),
            quote.currency.as_str()
        ],
    )?;

    Ok(())
}

pub fn add_tracked_stock(conn: &Connection, ticker: &str) -> Result<(), BoxError> {
    conn.execute(
        "REPLACE INTO TrackedStocks (ticker) VALUES (?)",
        params![ticker],
    )?;

    Ok(())
}

pub fn get_tracked_stocks(conn: &Connection) -> Result<Vec<String>, BoxError> {
    let mut stmt = conn.prepare("SELECT ticker FROM TrackedStocks")?;

    let tickers = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tickers)
}
