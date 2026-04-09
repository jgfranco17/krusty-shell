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

pub struct PtyManager(pub Mutex<HashMap<String, PtySession>>);

pub fn spawn_session(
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

pub fn write_to_session(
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

pub fn resize_session(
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

pub fn close_session(
    sessions: &Mutex<HashMap<String, PtySession>>,
    id: &str,
) -> Result<()> {
    let mut map = sessions.lock().unwrap();
    if let Some(mut session) = map.remove(id) {
        // Best-effort kill; process may already be dead
        let _ = session.child.kill();
    }
    Ok(())
}
