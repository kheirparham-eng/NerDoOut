pub mod commands;
pub mod db;
pub mod domain;
pub mod error;
pub mod services;

use crate::error::{AppError, Result};
use chrono::Utc;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::Manager;

#[derive(Clone, Debug)]
pub struct AppState {
    pub db_path: PathBuf,
}

impl AppState {
    pub fn open_conn(&self) -> Result<Connection> {
        let conn = Connection::open(&self.db_path)?;
        conn.pragma_update(None, "foreign_keys", &1i32)?;
        Ok(conn)
    }
}

pub type Timestamp = String;

pub fn now_utc() -> Timestamp {
    Utc::now().to_rfc3339()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

impl From<i32> for Rating {
    fn from(v: i32) -> Self {
        match v {
            1 => Rating::Again,
            2 => Rating::Hard,
            3 => Rating::Good,
            4 => Rating::Easy,
            _ => Rating::Again,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum CardState {
    New = 0,
    Learning = 1,
    Review = 2,
    Relearning = 3,
}

impl From<i32> for CardState {
    fn from(v: i32) -> Self {
        match v {
            1 => CardState::Learning,
            2 => CardState::Review,
            3 => CardState::Relearning,
            _ => CardState::New,
        }
    }
}

impl CardState {
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

fn default_db_dir() -> Result<PathBuf> {
    let appdata = std::env::var("APPDATA")
        .map_err(|e| AppError::Internal(format!("APPDATA environment variable not found: {e}")))?;
    let dir = PathBuf::from(appdata).join("NerDOut");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_dir = default_db_dir().expect("failed to create app data dir");
            let db_path = db_dir.join("nerdout.db");
            {
                let conn = rusqlite::Connection::open(&db_path).expect("failed to open database");
                conn.pragma_update(None, "foreign_keys", &1i32)
                    .expect("failed to set foreign_keys");
                db::migrations::run(&conn).expect("failed to run migrations");
            }
            app.manage(AppState { db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::deck::list_decks,
            commands::deck::create_deck,
            commands::deck::rename_deck,
            commands::deck::delete_deck,
            commands::deck::get_deck,
            commands::card::list_cards,
            commands::card::create_card,
            commands::card::update_card,
            commands::card::delete_card,
            commands::study::get_due_cards,
            commands::study::record_review,
            commands::study::dashboard_counts,
            commands::statistics::get_statistics,
            commands::settings::get_settings,
            commands::settings::set_setting,
            commands::backup::list_backups,
            commands::backup::create_backup,
            commands::backup::restore_backup,
            commands::backup::set_backup_location,
            commands::import::import_csv,
            commands::export::export_csv,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
