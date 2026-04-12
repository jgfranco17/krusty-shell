use std::{fs, path::PathBuf, sync::Mutex};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVar {
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub default_shell: Option<String>,
    #[serde(default)]
    pub env_vars: Vec<EnvVar>,
}

pub struct ConfigState(pub Mutex<AppConfig>);

pub fn config_path() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("krusty-shell");
    path.push("config.toml");
    path
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    match fs::read_to_string(&path) {
        Ok(content) => toml::from_str(&content).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn persist_config(config: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(config)?;
    fs::write(&path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.default_shell, None);
        assert_eq!(config.env_vars.len(), 0);
    }

    #[test]
    fn test_env_var_creation() {
        let env_var = EnvVar {
            key: "TEST_KEY".to_string(),
            value: "test_value".to_string(),
            enabled: true,
        };
        assert_eq!(env_var.key, "TEST_KEY");
        assert_eq!(env_var.value, "test_value");
        assert!(env_var.enabled);
    }

    #[test]
    fn test_app_config_with_shell() {
        let config = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![],
        };
        assert_eq!(config.default_shell, Some("/bin/bash".to_string()));
    }

    #[test]
    fn test_app_config_serialization() {
        let config = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![
                EnvVar {
                    key: "PATH".to_string(),
                    value: "/usr/bin".to_string(),
                    enabled: true,
                },
                EnvVar {
                    key: "EDITOR".to_string(),
                    value: "vim".to_string(),
                    enabled: false,
                },
            ],
        };

        let toml_str = toml::to_string_pretty(&config).unwrap();
        let deserialized: AppConfig = toml::from_str(&toml_str).unwrap();

        assert_eq!(deserialized.default_shell, Some("/bin/bash".to_string()));
        assert_eq!(deserialized.env_vars.len(), 2);
        assert_eq!(deserialized.env_vars[0].key, "PATH");
        assert!(!deserialized.env_vars[1].enabled);
    }

    #[test]
    fn test_config_state_thread_safety() {
        let config = AppConfig {
            default_shell: Some("/bin/zsh".to_string()),
            env_vars: vec![],
        };
        let state = ConfigState(Mutex::new(config));

        // Test that we can lock and access the config from multiple logical contexts
        {
            let guard = state.0.lock().unwrap();
            assert_eq!(guard.default_shell, Some("/bin/zsh".to_string()));
        }

        // Lock should be released
        {
            let guard = state.0.lock().unwrap();
            assert_eq!(guard.default_shell, Some("/bin/zsh".to_string()));
        }
    }

    #[test]
    fn test_multiple_env_vars() {
        let config = AppConfig {
            default_shell: Some("/bin/sh".to_string()),
            env_vars: vec![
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
            ],
        };

        assert_eq!(config.env_vars.len(), 3);
        let enabled_vars: Vec<_> = config.env_vars.iter().filter(|v| v.enabled).collect();
        assert_eq!(enabled_vars.len(), 2);
    }

    #[test]
    fn test_config_clone() {
        let original = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![EnvVar {
                key: "TEST".to_string(),
                value: "val".to_string(),
                enabled: true,
            }],
        };

        let cloned = original.clone();
        assert_eq!(cloned.default_shell, original.default_shell);
        assert_eq!(cloned.env_vars.len(), original.env_vars.len());
    }
}
