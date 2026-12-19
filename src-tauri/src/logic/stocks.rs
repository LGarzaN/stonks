use rusqlite::Connection;
use tokio::sync::Mutex;

use crate::{data::db, models::BoxError};

pub async fn add_tracked_stock(conn: &Mutex<Connection>, ticker: &str) -> Result<(), BoxError> {
    db::add_tracked_stock(&*conn.lock().await, ticker)?;
    Ok(())
}

pub async fn get_tracked_stocks(conn: &Mutex<Connection>) -> Result<Vec<String>, BoxError> {
    let stocks = db::get_tracked_stocks(&*conn.lock().await)?;
    Ok(stocks)
}
