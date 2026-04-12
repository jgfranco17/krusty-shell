// Test utilities for the Tauri backend
// This module provides helper functions and fixtures for testing

use crate::config::{AppConfig, EnvVar};

pub fn default_test_config() -> AppConfig {
    AppConfig {
        default_shell: Some("/bin/bash".to_string()),
        env_vars: vec![],
    }
}

pub fn config_with_env_vars() -> AppConfig {
    AppConfig {
        default_shell: Some("/bin/bash".to_string()),
        env_vars: vec![
            EnvVar {
                key: "TEST_VAR1".to_string(),
                value: "value1".to_string(),
                enabled: true,
            },
            EnvVar {
                key: "TEST_VAR2".to_string(),
                value: "value2".to_string(),
                enabled: false,
            },
            EnvVar {
                key: "TEST_VAR3".to_string(),
                value: "value3".to_string(),
                enabled: true,
            },
        ],
    }
}

pub fn config_with_shell(shell: &str) -> AppConfig {
    AppConfig {
        default_shell: Some(shell.to_string()),
        env_vars: vec![],
    }
}

pub fn test_env_var(key: &str, value: &str, enabled: bool) -> EnvVar {
    EnvVar {
        key: key.to_string(),
        value: value.to_string(),
        enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_test_config() {
        let config = default_test_config();
        assert_eq!(config.default_shell, Some("/bin/bash".to_string()));
        assert_eq!(config.env_vars.len(), 0);
    }

    #[test]
    fn test_config_with_env_vars_helper() {
        let config = config_with_env_vars();
        assert_eq!(config.env_vars.len(), 3);
        let enabled = config.env_vars.iter().filter(|v| v.enabled).count();
        assert_eq!(enabled, 2);
    }

    #[test]
    fn test_config_with_custom_shell() {
        let config = config_with_shell("/bin/zsh");
        assert_eq!(config.default_shell, Some("/bin/zsh".to_string()));
    }

    #[test]
    fn test_env_var_helper() {
        let var = test_env_var("KEY", "VALUE", true);
        assert_eq!(var.key, "KEY");
        assert_eq!(var.value, "VALUE");
        assert!(var.enabled);
    }
}
