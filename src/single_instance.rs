//! Only one copy of the app runs at a time. A second launch asks the running copy to show its window, then exits.
//!
//! The lock is an OS file lock (released automatically if the process dies). The running copy listens on a
//! localhost port, written to a file next to the lock, for "show" requests.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

const LOCK_FILE: &str = "instance.lock";
const PORT_FILE: &str = "instance.port";
const SHOW: &[u8] = b"show";

/// Held by the running copy for its whole lifetime.
pub struct Primary {
    _lock: File,
    show_requested: Arc<AtomicBool>,
    ctx: Arc<OnceLock<eframe::egui::Context>>,
}

pub enum Instance {
    Primary(Primary),
    /// Another copy is running and was asked to show itself.
    Secondary,
}

/// Takes the lock. `wait` lets a copy started by the updater wait for the old one to exit.
pub fn acquire(data_dir: &Path, wait: Duration) -> std::io::Result<Instance> {
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(data_dir.join(LOCK_FILE))?;
    let started = Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) if started.elapsed() < wait => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                notify_running(data_dir);
                return Ok(Instance::Secondary);
            }
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
    }

    let show_requested = Arc::new(AtomicBool::new(false));
    let ctx: Arc<OnceLock<eframe::egui::Context>> = Arc::new(OnceLock::new());
    match TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) {
        Ok(listener) => {
            let port = listener.local_addr()?.port();
            std::fs::write(data_dir.join(PORT_FILE), port.to_string())?;
            let (flag, ctx) = (show_requested.clone(), ctx.clone());
            std::thread::Builder::new()
                .name("single-instance".into())
                .spawn(move || {
                    for mut stream in listener.incoming().flatten() {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                        let mut buf = [0u8; 4];
                        if stream.read_exact(&mut buf).is_ok() && buf == SHOW {
                            flag.store(true, Ordering::Relaxed);
                            if let Some(ctx) = ctx.get() {
                                ctx.request_repaint();
                            }
                        }
                    }
                })?;
        }
        Err(e) => tracing::warn!("single-instance listener not started: {e}"),
    }
    Ok(Instance::Primary(Primary {
        _lock: lock,
        show_requested,
        ctx,
    }))
}

impl Primary {
    /// Lets the listener wake the UI when a second launch asks to be shown.
    pub fn set_context(&self, ctx: &eframe::egui::Context) {
        let _ = self.ctx.set(ctx.clone());
    }

    /// True once after another launch asked this copy to show itself.
    pub fn take_show_request(&self) -> bool {
        self.show_requested.swap(false, Ordering::Relaxed)
    }
}

fn notify_running(data_dir: &Path) {
    let Some(port) = std::fs::read_to_string(data_dir.join(PORT_FILE))
        .ok()
        .and_then(|s| s.trim().parse::<u16>().ok())
    else {
        return;
    };
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(1)) {
        let _ = stream.write_all(SHOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_acquire_is_secondary() {
        let dir = std::env::temp_dir().join(format!("si-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = acquire(&dir, Duration::ZERO).unwrap();
        assert!(matches!(first, Instance::Primary(_)));
        let second = acquire(&dir, Duration::ZERO).unwrap();
        assert!(matches!(second, Instance::Secondary));
        drop(first);
        let third = acquire(&dir, Duration::from_secs(1)).unwrap();
        assert!(matches!(third, Instance::Primary(_)));
        drop(third);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
