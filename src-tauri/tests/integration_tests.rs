// Integration tests for the Tauri backend

#[cfg(test)]
mod integration_tests {
    // Note: Full integration tests would require a running Tauri app context,
    // so we test the logical flows here instead.

    #[test]
    fn test_config_and_env_vars_together() {
        use krusty_lib::config::{AppConfig, EnvVar};

        let config = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![
                EnvVar {
                    key: "HOME".to_string(),
                    value: "/home/user".to_string(),
                    enabled: true,
                },
                EnvVar {
                    key: "DEBUG".to_string(),
                    value: "true".to_string(),
                    enabled: true,
                },
            ],
        };

        // Verify the config and env vars work together
        assert_eq!(config.default_shell, Some("/bin/bash".to_string()));
        assert_eq!(config.env_vars.len(), 2);

        // Count enabled vars
        let enabled_count = config.env_vars.iter().filter(|v| v.enabled).count();
        assert_eq!(enabled_count, 2);
    }

    #[test]
    fn test_config_thread_safe_with_mutations() {
        use krusty_lib::config::{AppConfig, ConfigState};
        use std::sync::Mutex;

        let config = AppConfig {
            default_shell: Some("/bin/zsh".to_string()),
            env_vars: vec![],
        };

        let state = ConfigState(Mutex::new(config));

        // Simulate reading and writing
        {
            let config_ref = state.0.lock().unwrap();
            assert_eq!(config_ref.default_shell, Some("/bin/zsh".to_string()));
        }

        // Simulate mutation
        {
            let mut config_ref = state.0.lock().unwrap();
            config_ref.default_shell = Some("/bin/fish".to_string());
        }

        // Verify mutation persisted
        {
            let config_ref = state.0.lock().unwrap();
            assert_eq!(config_ref.default_shell, Some("/bin/fish".to_string()));
        }
    }

    #[test]
    fn test_shell_resolution_hierarchy() {
        // Test the resolution hierarchy
        let explicit_shell = Some("zsh".to_string());
        let config_shell = Some("bash".to_string());
        let env_shell = Some("fish".to_string());

        // Priority 1: explicit parameter
        let resolved = explicit_shell
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| config_shell.clone().filter(|s| !s.is_empty()))
            .or_else(|| env_shell.clone().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "/bin/sh".to_string());
        assert_eq!(resolved, "zsh");

        // Priority 2: config if explicit is None
        let resolved = (None as Option<String>)
            .filter(|s| !s.is_empty())
            .or_else(|| config_shell.clone().filter(|s| !s.is_empty()))
            .or_else(|| env_shell.clone().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "/bin/sh".to_string());
        assert_eq!(resolved, "bash");

        // Priority 3: env if explicit and config are None
        let resolved = (None as Option<String>)
            .filter(|s| !s.is_empty())
            .or_else(|| (None as Option<String>).filter(|s| !s.is_empty()))
            .or_else(|| env_shell.clone().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "/bin/sh".to_string());
        assert_eq!(resolved, "fish");

        // Priority 4: fallback to /bin/sh
        let resolved = (None as Option<String>)
            .filter(|s| !s.is_empty())
            .or_else(|| (None as Option<String>).filter(|s| !s.is_empty()))
            .or_else(|| (None as Option<String>).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "/bin/sh".to_string());
        assert_eq!(resolved, "/bin/sh");
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        use krusty_lib::config::{AppConfig, EnvVar};

        let original = AppConfig {
            default_shell: Some("/bin/bash".to_string()),
            env_vars: vec![
                EnvVar {
                    key: "EDITOR".to_string(),
                    value: "vim".to_string(),
                    enabled: true,
                },
                EnvVar {
                    key: "PAGER".to_string(),
                    value: "less".to_string(),
                    enabled: false,
                },
            ],
        };

        // Serialize to TOML
        let toml_str = toml::to_string_pretty(&original).unwrap();

        // Deserialize from TOML
        let deserialized: AppConfig = toml::from_str(&toml_str).unwrap();

        // Verify roundtrip
        assert_eq!(deserialized.default_shell, original.default_shell);
        assert_eq!(deserialized.env_vars.len(), original.env_vars.len());
        assert_eq!(deserialized.env_vars[0].key, "EDITOR");
        assert!(!deserialized.env_vars[1].enabled);
    }

    #[test]
    fn test_error_handling_consistency() {
        use anyhow::anyhow;

        // Test that error conversion is consistent
        let original_error = anyhow!("test error");
        let error_string = original_error.to_string();
        let remapped: Result<(), String> = Err(error_string);

        assert!(remapped.is_err());
        if let Err(msg) = remapped {
            assert_eq!(msg, "test error");
        }
    }

    #[test]
    fn test_uuid_uniqueness_in_session_flow() {
        use uuid::Uuid;

        // Simulate creating multiple session IDs
        let id1 = Uuid::new_v4().to_string();
        let id2 = Uuid::new_v4().to_string();
        let id3 = Uuid::new_v4().to_string();

        // Verify all are unique
        let ids = vec![id1.clone(), id2.clone(), id3.clone()];
        let unique_ids: std::collections::HashSet<_> = ids.iter().cloned().collect();
        assert_eq!(unique_ids.len(), 3);

        // Verify format (UUID v4 has 36 chars with hyphens)
        for id in &ids {
            assert_eq!(id.len(), 36);
        }
    }
}
