# In-app updater

Build it as an `updater` module with no egui dependency, plus a Settings section and an update banner in the UI.

## Version
- The running version is `env!("CARGO_PKG_VERSION")`. The Release workflow stamps the real version into it, so a local build reports `0.0.0`.
- In debug builds (`cfg!(debug_assertions)`), skip automatic checks and show "Development build" in Settings.
- Compare versions with the `semver` crate, after stripping the leading `v` from the tag. Never compare them as strings.

## Checking
- Request `GET https://api.github.com/repos/{owner}/{repo}/releases/latest` with the headers `User-Agent: <APP_NAME>` (GitHub requires one) and `Accept: application/vnd.github+json`.
- Private repo: add `Authorization: Bearer <token>`. The token is a fine-grained PAT with read-only access to this repo's Contents, stored in the OS keyring and entered once in Settings. Never hard-code or log it.
- The response has `tag_name`, `body` (the release notes) and `assets[]` (`name`, `url`, `browser_download_url`).
- Check on a background thread or task and send the result to the UI over a channel. Do it automatically at most once every 24 hours, saving `last_checked` in settings, and always when the user clicks Check now.
- If the check fails (offline, rate-limited, bad token), log it, show "Couldn't check for updates" with the reason in Settings, and never show a modal error.

## Prompting
- If a newer version exists, show a slim banner: "Version X is available" with **View** and **Update** buttons. View shows the release notes, which are markdown, so use `egui_commonmark` or plain text.
- Offer "Skip this version", saving `skipped_version` in settings. A later version still triggers the banner.
- Never update without the user clicking Update. If a backup or other long job is running, disable Update until it finishes.

## Installing
1. Find the assets `<APP_NAME>-windows-x64.exe` and `.sha256`. Public repo: download via `browser_download_url`. Private repo: download the asset's API `url` with `Accept: application/octet-stream` and the token.
2. Stream the download to a temp file next to the current exe (`std::env::current_exe()`), showing progress.
3. Check the SHA-256 (`sha2` crate) against the `.sha256` file. If it doesn't match, delete the file and report an error.
4. Copy the current exe to `<APP_NAME>.old.exe` in the same folder (overwriting any older one), then call `self_replace::self_replace(&new_path)` and delete the temp file.
5. Start the new exe with `std::process::Command` and the argument `--after-update`, then close the current app cleanly (save state first). The new process waits up to ~5 s to take the single-instance lock while the old one exits.

## Install location
- The app runs from `%LOCALAPPDATA%\Programs\<APP_NAME>\` or any other folder the user can write to. On startup, if the exe's folder isn't writable (for example under `Program Files`), disable Update and say why in Settings rather than failing halfway through.

## Rollback
- If `<APP_NAME>.old.exe` exists, Settings shows **Restore previous version (vX)**. It swaps the two exes with `self_replace` the same way and restarts.
- Store the previous version number in settings when updating, so the button can show it.
- If the new version's settings migration ran, the old version must still start: older versions ignore unknown fields (`#[serde(default)]`), and the pre-migration backup file (`settings.v<N>.bak.json`) is restored when rolling back.

## Settings section (rendered by the UI)
Show the current version, last checked time and status, an "Automatically check for updates" toggle (on by default), a **Check now** button, **Restore previous version** when available, and for private repos a GitHub token field with Save and Clear.
