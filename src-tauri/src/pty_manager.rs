use std::{
    collections::HashMap,
    io::{Read, Write},
    sync::Mutex,
};

use anyhow::{anyhow, Result};
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::config::EnvVar;

#[derive(Clone, Serialize)]
struct PtyOutputPayload {
    id: String,
    data: String,
}

pub(crate) struct PtySession {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    _reader_thread: std::thread::JoinHandle<()>,
}

pub struct PtyManager(pub(crate) Mutex<HashMap<String, PtySession>>);

pub(crate) fn spawn_session(
    id: String,
    shell: String,
    env_vars: Vec<EnvVar>,
    app_handle: AppHandle,
    sessions: &Mutex<HashMap<String, PtySession>>,
) -> Result<()> {
    let pty_system = native_pty_system();

    let pair = pty_system.openpty(PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    })?;

    let mut cmd = CommandBuilder::new(&shell);
    for ev in &env_vars {
        if ev.enabled {
            cmd.env(&ev.key, &ev.value);
        }
    }

    let child = pair.slave.spawn_command(cmd)?;
    // Drop slave after spawn so the shell gets EOF/SIGHUP when master closes
    drop(pair.slave);

    let master = pair.master;
    let writer = master.take_writer()?;
    let mut reader = master.try_clone_reader()?;

    let reader_id = id.clone();
    let reader_thread = std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let data = String::from_utf8_lossy(&buf[..n]).into_owned();
                    let _ = app_handle.emit(
                        "pty-output",
                        PtyOutputPayload {
                            id: reader_id.clone(),
                            data,
                        },
                    );
                }
            }
        }
    });

    let session = PtySession {
        master,
        writer,
        child,
        _reader_thread: reader_thread,
    };

    sessions.lock().unwrap().insert(id, session);
    Ok(())
}

pub(crate) fn write_to_session(
    sessions: &Mutex<HashMap<String, PtySession>>,
    id: &str,
    data: &[u8],
) -> Result<()> {
    let mut map = sessions.lock().unwrap();
    let session = map
        .get_mut(id)
        .ok_or_else(|| anyhow!("session not found: {id}"))?;
    session.writer.write_all(data)?;
    session.writer.flush()?;
    Ok(())
}

pub(crate) fn resize_session(
    sessions: &Mutex<HashMap<String, PtySession>>,
    id: &str,
    rows: u16,
    cols: u16,
) -> Result<()> {
    let map = sessions.lock().unwrap();
    let session = map
        .get(id)
        .ok_or_else(|| anyhow!("session not found: {id}"))?;
    session.master.resize(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    })?;
    Ok(())
}

pub(crate) fn close_session(sessions: &Mutex<HashMap<String, PtySession>>, id: &str) -> Result<()> {
    let mut map = sessions.lock().unwrap();
    if let Some(mut session) = map.remove(id) {
        // Best-effort kill; process may already be dead
        let _ = session.child.kill();
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pty_manager_creation() {
        let manager = PtyManager(Mutex::new(HashMap::new()));
        let sessions = manager.0.lock().unwrap();
        assert_eq!(sessions.len(), 0);
    }

    #[test]
    fn test_pty_manager_empty_session_write_fails() {
        let sessions = Mutex::new(HashMap::<String, PtySession>::new());
        let result = write_to_session(&sessions, "nonexistent", b"test");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("session not found"));
    }

    #[test]
    fn test_pty_manager_empty_session_resize_fails() {
        let sessions = Mutex::new(HashMap::<String, PtySession>::new());
        let result = resize_session(&sessions, "nonexistent", 24, 80);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("session not found"));
    }

    #[test]
    fn test_pty_manager_close_nonexistent_session() {
        let sessions = Mutex::new(HashMap::<String, PtySession>::new());
        // close_session should not fail even if session doesn't exist
        let result = close_session(&sessions, "nonexistent");
        assert!(result.is_ok());
    }

    #[test]
    fn test_pty_output_payload_serialization() {
        let payload = PtyOutputPayload {
            id: "test-id".to_string(),
            data: "test data".to_string(),
        };

        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("test-id"));
        assert!(json.contains("test data"));
    }

    #[test]
    fn test_env_var_filtering() {
        let env_vars = [
            EnvVar {
                key: "ENABLED".to_string(),
                value: "yes".to_string(),
                enabled: true,
            },
            EnvVar {
                key: "DISABLED".to_string(),
                value: "no".to_string(),
                enabled: false,
            },
        ];

        let enabled: Vec<_> = env_vars.iter().filter(|v| v.enabled).collect();
        assert_eq!(enabled.len(), 1);
        assert_eq!(enabled[0].key, "ENABLED");
    }

    #[test]
    fn test_pty_size_creation() {
        let size = PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        };

        assert_eq!(size.rows, 24);
        assert_eq!(size.cols, 80);
        assert_eq!(size.pixel_width, 0);
        assert_eq!(size.pixel_height, 0);
    }

    #[test]
    fn test_pty_size_custom_dimensions() {
        let size = PtySize {
            rows: 40,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        };

        assert_eq!(size.rows, 40);
        assert_eq!(size.cols, 120);
    }

    #[test]
    fn test_pty_manager_concurrent_access() {
        let manager = PtyManager(Mutex::new(HashMap::new()));

        // Test that we can acquire multiple locks sequentially
        {
            let _sessions1 = manager.0.lock().unwrap();
            // Lock should be released after this scope
        }

        {
            let _sessions2 = manager.0.lock().unwrap();
            // Should be able to acquire lock again
        }
    }

    #[test]
    fn test_command_builder_new() {
        let cmd = CommandBuilder::new("/bin/bash");
        // Just verify we can create a CommandBuilder without panicking
        let _ = cmd;
    }
}
