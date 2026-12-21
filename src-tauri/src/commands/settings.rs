use crate::db::SettingsDao;
use crate::error::Result;
use crate::AppState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SettingsResource {
    pub daily_new_limit: i32,
    pub daily_review_limit: i32,
    pub desired_retention: f64,
    pub auto_backup_enabled: bool,
    pub backup_location: Option<String>,
    pub theme: String,
}

#[tauri::command]
pub fn get_settings(state: tauri::State<'_, AppState>) -> Result<SettingsResource> {
    let conn = state.open_conn()?;
    Ok(SettingsResource {
        daily_new_limit: SettingsDao::get_i32(&conn, "daily_new_limit", 20)?,
        daily_review_limit: SettingsDao::get_i32(&conn, "daily_review_limit", 200)?,
        desired_retention: SettingsDao::get_f64(&conn, "desired_retention", 0.9)?,
        auto_backup_enabled: SettingsDao::get_bool(&conn, "auto_backup_enabled")?,
        backup_location: SettingsDao::get(&conn, "backup_location")?,
        theme: SettingsDao::get(&conn, "theme")
            .map(|o| o.unwrap_or_else(|| "light".to_string()))?,
    })
}

#[derive(Debug, Deserialize)]
pub struct SetSettingInput {
    pub key: String,
    pub value: String,
}

#[tauri::command]
pub fn set_setting(
    state: tauri::State<'_, AppState>,
    input: SetSettingInput,
) -> Result<()> {
    // Validate known keys to avoid arbitrary writes.
    let allowed = [
        "daily_new_limit",
        "daily_review_limit",
        "desired_retention",
        "auto_backup_enabled",
        "backup_location",
        "theme",
    ];
    if !allowed.contains(&input.key.as_str()) {
        return Err(crate::error::AppError::Validation(format!(
            "Setting '{}' is not supported",
            input.key
        )));
    }
    let conn = state.open_conn()?;
    SettingsDao::set(&conn, &input.key, &input.value)
}
