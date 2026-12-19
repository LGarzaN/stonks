use tauri::State;
use tracing::warn;

use crate::{
    logic::{price, stocks},
    models::{AppState, Quote},
};

/// Frontend: `invoke<Quote[]>("get_prices", { tickers: ["IVV", "ACWI"] })`
#[tauri::command]
pub async fn get_prices(
    state: State<'_, AppState>,
    tickers: Vec<String>,
) -> Result<Vec<Quote>, String> {
    let tickers = tickers
        .into_iter()
        .map(|t| t.trim().to_uppercase())
        .collect();

    price::get_prices(&state.conn, tickers).await.map_err(|e| {
        warn!(error = %e, "failed to fetch quotes");
        e.to_string()
    })
}

#[tauri::command]
pub async fn add_tracked_stock(state: State<'_, AppState>, ticker: &str) -> Result<(), String> {
    stocks::add_tracked_stock(&state.conn, ticker)
        .await
        .map_err(|e| {
            warn!(error = %e, "failed to add tracked stock");
            e.to_string()
        })
}

#[tauri::command]
pub async fn get_tracked_stocks(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    stocks::get_tracked_stocks(&state.conn).await.map_err(|e| {
        warn!(error = %e, "failed to get tracked stocks");
        e.to_string()
    })
}
