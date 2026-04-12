pub mod commands;
pub mod config;
pub mod pty_manager;
#[cfg(test)]
mod test_helpers;

use std::{collections::HashMap, sync::Mutex};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = config::load_config();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(config::ConfigState(Mutex::new(initial_config)))
        .manage(pty_manager::PtyManager(Mutex::new(HashMap::new())))
        .invoke_handler(tauri::generate_handler![
            commands::create_session,
            commands::close_session,
            commands::write_to_session,
            commands::resize_session,
            commands::get_config,
            commands::save_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
