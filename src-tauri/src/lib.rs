mod commands;
mod data;
mod logic;
mod models;

use rusqlite::Connection;
use tauri::{Manager, async_runtime::Mutex};

use crate::models::AppState;

// Template demo command, still used by the untouched frontend (src/App.tsx).
// Remove it once the frontend stops calling it.
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Searches the current dir and its parents, so `.env` in src-tauri/ or the project root works in dev.
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // e.g. ~/Library/Application Support/com.luisgn.stonks/stonks.db
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;

            let conn = Connection::open(data_dir.join("stonks.db"))?;
            // Embedded at compile time so it works in a bundled app.
            conn.execute_batch(include_str!("data/schema.sql"))?;

            app.manage(AppState {
                conn: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::get_prices,
            commands::add_tracked_stock,
            commands::get_tracked_stocks
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
