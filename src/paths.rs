//! Where the app keeps its files: `%APPDATA%\<Org>\<App>\config` and `%LOCALAPPDATA%\<Org>\<App>\data` on Windows.

use std::path::PathBuf;
use std::sync::OnceLock;

use crate::config;

pub struct Paths {
    /// Settings and other small config files.
    pub config: PathBuf,
    /// App data, lock files, crash marker.
    pub data: PathBuf,
    /// Log files (inside `data`).
    pub logs: PathBuf,
}

pub fn get() -> &'static Paths {
    static PATHS: OnceLock<Paths> = OnceLock::new();
    PATHS.get_or_init(|| {
        let (config, data) =
            match directories::ProjectDirs::from("com", config::ORG, config::DISPLAY_NAME) {
                Some(d) => (
                    d.config_dir().to_path_buf(),
                    d.data_local_dir().to_path_buf(),
                ),
                // No home folder (rare): fall back to a folder next to the exe.
                None => {
                    let base = std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|p| p.join("app-data")))
                        .unwrap_or_else(|| PathBuf::from("app-data"));
                    (base.join("config"), base.join("data"))
                }
            };
        let logs = data.join("logs");
        for dir in [&config, &data, &logs] {
            let _ = std::fs::create_dir_all(dir);
        }
        Paths { config, data, logs }
    })
}

/// Opens a folder in the system file manager.
pub fn open_folder(path: &std::path::Path) {
    #[cfg(windows)]
    let cmd = "explorer";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(all(unix, not(target_os = "macos")))]
    let cmd = "xdg-open";
    if let Err(e) = std::process::Command::new(cmd).arg(path).spawn() {
        tracing::warn!("could not open {}: {e}", path.display());
    }
}
