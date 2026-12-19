use std::{error::Error, str::FromStr};

use chrono::{DateTime, Utc};
use rusqlite::Connection;
use tauri::async_runtime::Mutex;

/// Error type for anything that may be held across an `.await` inside a
/// Tauri command: those futures must be `Send`, so the error must be too.
pub type BoxError = Box<dyn Error + Send + Sync>;

#[derive(serde::Serialize)]
pub enum TransactionType { Buy, Sell }

/// Shared state managed by Tauri (`app.manage(...)`), read in commands via `State<AppState>`.
pub struct AppState {
    pub conn: Mutex<Connection>,
}


#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")] // serialize as "USD"/"MXN", matching as_str()
pub enum Currency { Mxn, Usd }

impl Currency {
    pub fn as_str(&self) -> &'static str {
        match self {
            Currency::Usd => "USD",
            Currency::Mxn => "MXN",
        }
    }
}

impl FromStr for Currency {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "USD" => Ok(Currency::Usd),
            "MXN" => Ok(Currency::Mxn),
            other => Err(format!("Unknown currency '{other}'")),
        }
    }
}

#[derive(serde::Serialize)]
pub struct Quote {
    pub ticker: String,
    pub price_cents: i64,
    pub fetched_at: DateTime<Utc>,
    pub currency: Currency
}

#[derive(serde::Serialize)]
pub struct Holding {
    pub ticker: String,
    pub shares: u32,
    pub total_investment_cents: i32
}

#[derive(serde::Serialize)]
pub struct Transaction {
    pub ticker: String,
    pub transaction_type: TransactionType,
    pub timestamp: DateTime<Utc>,
    pub shares: u32,
    pub price_per_share_cents: i64,
    pub currency: Currency
}


