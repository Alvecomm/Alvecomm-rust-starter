//! App identity. `ars new` fills these in when it creates an app; edit them here if you rename it.

/// Cargo package and exe name.
pub const APP_NAME: &str = "alvecomm-app";
/// Name shown in the window title and the UI.
pub const DISPLAY_NAME: &str = "Alvecomm App";
/// Organisation, used for the config/data folder location.
pub const ORG: &str = "Alvecomm";
/// GitHub `owner/repo` whose Releases the updater checks.
pub const GITHUB_REPO: &str = "Alvecomm/Alvecomm-rust-starter";

/// Version of this build. The Release workflow stamps the real number; local builds report 0.0.0.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Local and debug builds skip automatic update checks.
pub fn is_dev_build() -> bool {
    cfg!(debug_assertions) || VERSION == "0.0.0"
}

pub fn repo_url() -> String {
    format!("https://github.com/{GITHUB_REPO}")
}
