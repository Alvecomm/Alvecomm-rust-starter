//! Self-update from GitHub Releases. No UI code here: the UI calls these on a background thread.
//!
//! Flow: `check` → user clicks Update → `install` (download, verify SHA-256, keep the old exe, replace) →
//! `restart_after_update`. `rollback` puts the previous exe back.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::config::{APP_NAME, GITHUB_REPO};

const KEYRING_USER: &str = "github-token";

#[derive(Debug, Clone)]
pub struct Release {
    pub version: Version,
    pub notes: String,
    exe_url: String,
    sha_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    body: Option<String>,
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    /// API url: works for private repos with a token and `Accept: application/octet-stream`.
    url: String,
    browser_download_url: String,
}

/// Name of the release asset for this platform, e.g. `my-app-windows-x64.exe`.
pub fn asset_name() -> String {
    let os = std::env::consts::OS;
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{APP_NAME}-{os}-{arch}{}", std::env::consts::EXE_SUFFIX)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(APP_NAME)
        .build()
        .into()
}

fn get(url: &str, accept: &str, token: Option<&str>) -> Result<ureq::http::Response<ureq::Body>> {
    let mut req = agent().get(url).header("Accept", accept);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    req.call().with_context(|| format!("requesting {url}"))
}

/// Returns the latest release if it is newer than `current`.
pub fn check(current: &str, token: Option<&str>) -> Result<Option<Release>> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let gh: GhRelease = get(&url, "application/vnd.github+json", token)?
        .body_mut()
        .read_json()
        .context("reading release info")?;
    let latest = Version::parse(gh.tag_name.trim_start_matches('v'))
        .with_context(|| format!("release tag {:?} is not a version", gh.tag_name))?;
    let current = Version::parse(current).context("current version")?;
    if latest <= current {
        return Ok(None);
    }
    let name = asset_name();
    let pick = |wanted: &str| -> Result<String> {
        let a = gh
            .assets
            .iter()
            .find(|a| a.name == wanted)
            .ok_or_else(|| anyhow!("release {latest} has no asset named {wanted}"))?;
        Ok(if token.is_some() {
            a.url.clone()
        } else {
            a.browser_download_url.clone()
        })
    };
    Ok(Some(Release {
        exe_url: pick(&name)?,
        sha_url: pick(&format!("{name}.sha256"))?,
        version: latest,
        notes: gh.body.unwrap_or_default(),
    }))
}

fn current_exe() -> Result<PathBuf> {
    std::env::current_exe().context("finding the running exe")
}

fn old_exe_path(exe: &Path) -> PathBuf {
    exe.with_file_name(format!("{APP_NAME}.old{}", std::env::consts::EXE_SUFFIX))
}

/// False when the app can't replace itself, e.g. when installed under Program Files.
pub fn exe_dir_writable() -> bool {
    let Ok(exe) = current_exe() else { return false };
    let probe = exe.with_file_name(".write-test");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Downloads and installs `release`, keeping the current exe as `<app>.old.exe`. Call `restart_after_update` next.
pub fn install(release: &Release, token: Option<&str>, progress: &dyn Fn(f32)) -> Result<()> {
    let exe = current_exe()?;
    let tmp = exe.with_file_name(format!("{APP_NAME}.download"));

    let expected = {
        let mut text = String::new();
        get(&release.sha_url, "application/octet-stream", token)?
            .body_mut()
            .as_reader()
            .read_to_string(&mut text)?;
        text.split_whitespace()
            .next()
            .unwrap_or_default()
            .to_lowercase()
    };

    let mut resp = get(&release.exe_url, "application/octet-stream", token)?;
    let total: Option<u64> = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok());
    let mut reader = resp.body_mut().as_reader();
    let mut file =
        std::fs::File::create(&tmp).with_context(|| format!("creating {}", tmp.display()))?;
    let mut hasher = Sha256::new();
    let (mut buf, mut done) = (vec![0u8; 64 * 1024], 0u64);
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])?;
        done += n as u64;
        if let Some(total) = total.filter(|t| *t > 0) {
            progress(done as f32 / total as f32);
        }
    }
    file.flush()?;
    drop(file);

    let actual: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if actual != expected {
        let _ = std::fs::remove_file(&tmp);
        bail!("download is corrupted (checksum mismatch); nothing was changed");
    }

    std::fs::copy(&exe, old_exe_path(&exe)).context("keeping the previous version")?;
    self_replace::self_replace(&tmp).context("replacing the app")?;
    let _ = std::fs::remove_file(&tmp);
    tracing::info!("installed version {}", release.version);
    Ok(())
}

/// Starts the new exe. The caller then closes the app; the new copy waits for the single-instance lock.
pub fn restart_after_update() -> Result<()> {
    std::process::Command::new(current_exe()?)
        .arg("--after-update")
        .spawn()
        .context("starting the updated app")?;
    Ok(())
}

pub fn rollback_available() -> bool {
    current_exe()
        .map(|e| old_exe_path(&e).exists())
        .unwrap_or(false)
}

/// Puts the previous exe back. The caller restores pre-migration backups and restarts.
pub fn rollback() -> Result<()> {
    let exe = current_exe()?;
    let old = old_exe_path(&exe);
    if !old.exists() {
        bail!("no previous version is kept");
    }
    self_replace::self_replace(&old).context("restoring the previous version")?;
    let _ = std::fs::remove_file(&old);
    Ok(())
}

// --- Token for private repos (stored in the OS credential store, never in settings) ---

fn entry() -> Result<keyring::Entry> {
    keyring::Entry::new(APP_NAME, KEYRING_USER).context("opening the credential store")
}

pub fn load_token() -> Option<String> {
    entry()
        .ok()?
        .get_password()
        .ok()
        .filter(|t| !t.trim().is_empty())
}

pub fn save_token(token: &str) -> Result<()> {
    entry()?
        .set_password(token.trim())
        .context("saving the token")
}

pub fn clear_token() -> Result<()> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e).context("removing the token"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_name_has_app_and_platform() {
        let name = asset_name();
        assert!(name.starts_with(APP_NAME));
        if cfg!(all(windows, target_arch = "x86_64")) {
            assert_eq!(name, format!("{APP_NAME}-windows-x64.exe"));
        }
    }
}
