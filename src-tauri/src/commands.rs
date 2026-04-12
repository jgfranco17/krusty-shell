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
pub fn save_config(config: AppConfig, cfg: State<'_, ConfigState>) -> Result<(), String> {
    let mut state = cfg.0.lock().unwrap();
    *state = config.clone();
    drop(state);
    persist_config(&config).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EnvVar;
    use std::sync::Mutex;

    #[test]
    fn test_shell_resolution_explicit_shell() {
        let shell = Some("bash".to_string());
        let resolved = shell.filter(|s| !s.is_empty()).unwrap_or_default();
        assert_eq!(resolved, "bash");
    }

    #[test]
    fn test_shell_resolution_empty_string() {
        let shell = Some("".to_string());
        let resolved = shell
            .filter(|s| !s.is_empty())
            .or_else(|| Some("/bin/sh".to_string()))
            .unwrap_or_default();
        assert_eq!(resolved, "/bin/sh");
    }

    #[test]
    fn test_shell_resolution_none() {
        let shell: Option<String> = None;
        let resolved = shell
            .filter(|s| !s.is_empty())
            .or_else(|| Some("/bin/sh".to_string()))
            .unwrap_or_default();
        assert_eq!(resolved, "/bin/sh");
    }

    #[test]
    fn test_app_config_get_default() {
        let config = AppConfig::default();
        assert_eq!(config.default_shell, None);
        assert_eq!(config.env_vars.len(), 0);
    }

    #[test]
    fn test_app_config_clone() {
        let config = AppConfig {
            default_shell: Some("/bin/zsh".to_string()),
            env_vars: vec![EnvVar {
                key: "TEST".to_string(),
                value: "value".to_string(),
                enabled: true,
            }],
        };

        let cloned = config.clone();
        assert_eq!(cloned.default_shell, config.default_shell);
        assert_eq!(cloned.env_vars.len(), config.env_vars.len());
    }

    #[test]
    fn test_config_state_creation() {
        let config = AppConfig::default();
        let state = ConfigState(Mutex::new(config));
        let locked = state.0.lock().unwrap();
        assert_eq!(locked.default_shell, None);
    }

    #[test]
    fn test_config_state_mutation() {
        let config = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![],
        };
        let state = ConfigState(Mutex::new(config));

        {
            let mut locked = state.0.lock().unwrap();
            locked.default_shell = Some("/bin/zsh".to_string());
        }

        {
            let locked = state.0.lock().unwrap();
            assert_eq!(locked.default_shell, Some("/bin/zsh".to_string()));
        }
    }

    #[test]
    fn test_env_vars_enabled_filtering() {
        let env_vars = [
            EnvVar {
                key: "VAR1".to_string(),
                value: "val1".to_string(),
                enabled: true,
            },
            EnvVar {
                key: "VAR2".to_string(),
                value: "val2".to_string(),
                enabled: false,
            },
            EnvVar {
                key: "VAR3".to_string(),
                value: "val3".to_string(),
                enabled: true,
            },
        ];

        let enabled: Vec<_> = env_vars.iter().filter(|v| v.enabled).collect();
        assert_eq!(enabled.len(), 2);
        assert_eq!(enabled[0].key, "VAR1");
        assert_eq!(enabled[1].key, "VAR3");
    }

    #[test]
    fn test_pty_manager_state_creation() {
        let pty = PtyManager(Mutex::new(std::collections::HashMap::new()));
        let sessions = pty.0.lock().unwrap();
        assert_eq!(sessions.len(), 0);
    }

    #[test]
    fn test_uuid_generation() {
        let id1 = uuid::Uuid::new_v4().to_string();
        let id2 = uuid::Uuid::new_v4().to_string();
        assert_ne!(id1, id2);
        // Should be valid UUID format (36 characters with hyphens)
        assert_eq!(id1.len(), 36);
    }

    #[test]
    fn test_error_propagation() {
        let error = anyhow::anyhow!("test error");
        let error_str = error.to_string();
        assert_eq!(error_str, "test error");
    }

    #[test]
    fn test_result_map_err() {
        let result: Result<(), anyhow::Error> = Err(anyhow::anyhow!("original error"));
        let mapped: Result<(), String> = result.map_err(|e| e.to_string());
        assert!(mapped.is_err());
    }
}
