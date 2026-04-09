use tauri::{AppHandle, State};

use crate::{
    config::{persist_config, AppConfig, ConfigState},
    pty_manager::{self, PtyManager},
};

#[tauri::command]
pub fn create_session(
    shell: Option<String>,
    pty: State<'_, PtyManager>,
    cfg: State<'_, ConfigState>,
    app: AppHandle,
) -> Result<String, String> {
    let (resolved_shell, env_vars) = {
        let config = cfg.0.lock().unwrap();
        let resolved = shell
            .filter(|s| !s.is_empty())
            .or_else(|| config.default_shell.clone().filter(|s| !s.is_empty()))
            .or_else(|| std::env::var("SHELL").ok())
            .unwrap_or_else(|| "/bin/sh".to_string());
        (resolved, config.env_vars.clone())
    };

    let id = uuid::Uuid::new_v4().to_string();
    pty_manager::spawn_session(id.clone(), resolved_shell, env_vars, app, &pty.0)
        .map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
pub fn close_session(id: String, pty: State<'_, PtyManager>) -> Result<(), String> {
    pty_manager::close_session(&pty.0, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn write_to_session(
    id: String,
    data: String,
    pty: State<'_, PtyManager>,
) -> Result<(), String> {
    pty_manager::write_to_session(&pty.0, &id, data.as_bytes()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn resize_session(
    id: String,
    rows: u16,
    cols: u16,
    pty: State<'_, PtyManager>,
) -> Result<(), String> {
    pty_manager::resize_session(&pty.0, &id, rows, cols).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_config(cfg: State<'_, ConfigState>) -> Result<AppConfig, String> {
    Ok(cfg.0.lock().unwrap().clone())
}

#[tauri::command]
pub fn save_config(
    config: AppConfig,
    cfg: State<'_, ConfigState>,
) -> Result<(), String> {
    let mut state = cfg.0.lock().unwrap();
    *state = config.clone();
    drop(state);
    persist_config(&config).map_err(|e| e.to_string())
}
