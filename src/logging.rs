//! File logging and the panic hook. Release builds have no console, so the log file is how you see what happened.

use std::path::{Path, PathBuf};

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

const CRASH_FILE: &str = "last_crash.txt";

/// Starts logging to `<logs>/app.log.<date>`. Keep the returned guard alive for the whole run.
pub fn init(logs_dir: &Path) -> WorkerGuard {
    let appender = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("app")
        .filename_suffix("log")
        .max_log_files(14)
        .build(logs_dir)
        .unwrap_or_else(|_| tracing_appender::rolling::never(logs_dir, "app.log"));
    let (writer, guard) = tracing_appender::non_blocking(appender);
    // Your code logs at DEBUG in debug builds (INFO in release); dependencies only log warnings.
    let own_level = if cfg!(debug_assertions) {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };
    let filter = Targets::new()
        .with_default(tracing::Level::WARN)
        .with_target(env!("CARGO_CRATE_NAME"), own_level);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(writer)
                .with_ansi(false),
        )
        .with(filter)
        .init();
    guard
}

/// Logs every panic and leaves a marker so the next start can tell the user the app crashed.
pub fn install_panic_hook(data_dir: &Path) {
    let marker = data_dir.join(CRASH_FILE);
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        tracing::error!(thread, location, "panic: {msg}");
        let _ = std::fs::write(&marker, format!("{msg}\n{location}\nthread: {thread}\n"));
        default_hook(info);
    }));
}

/// Returns (and clears) the message from a crash in the previous run, if there was one.
pub fn take_previous_crash(data_dir: &Path) -> Option<String> {
    let marker: PathBuf = data_dir.join(CRASH_FILE);
    let text = std::fs::read_to_string(&marker).ok()?;
    let _ = std::fs::remove_file(&marker);
    Some(text.lines().next().unwrap_or("unknown error").to_string())
}
