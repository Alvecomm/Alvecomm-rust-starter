# Alvecomm Rust Starter

A starter for fast, good-looking Windows desktop apps in Rust with [egui](https://github.com/emilk/egui), set up from the first commit so coding agents (Claude Code, OpenCode, Codex, local models) know how to work on it.

## What you get
- **App shell:** sidebar navigation, a Home screen with cards and an empty state, and a Settings screen.
- **Design system:** light and dark palettes, a spacing scale and text sizes in one file (`src/ui/theme.rs`), the bundled [Inter](https://rsms.me/inter/) font, and [Phosphor](https://phosphoricons.com/) icons.
- **Settings:** System / Light / Dark theme, update preferences, and an About section. Saved as JSON with a schema version and tested migrations.
- **Self-update from GitHub Releases:** a background check, an "update available" banner with release notes, a download verified by SHA-256, in-place replacement, and **Restore previous version**.
- **Desktop plumbing:** log files with daily rotation, a panic hook that reports crashes on the next start, single instance (a second launch focuses the running window), and a remembered window size and position.
- **Workflow:** CI (fmt, clippy, tests), a manual **Release** workflow where you pick patch, minor or major, a PR template, release labels, and Dependabot.
- **Agent instructions:** `AGENTS.md`, read by every agent (`CLAUDE.md` points to it), plus detailed skills in `.claude/skills/` (`rust-ui`, `rust-data`, `app-workflow`) that Claude Code and OpenCode load automatically.

## Create an app

### With the CLI (recommended)
```
cargo install --git https://github.com/Alvecomm/Alvecomm-rust-starter ars
ars new my-app
```
`ars` asks for a display name, your GitHub owner, and which database fits ("Who uses this app, and where?"), and whether to create the GitHub repo. It then copies the template, renames everything, makes the first commit, and optionally creates the repo with squash-only merges and release labels. To skip the questions:
```
ars new my-app --display-name "My App" --db sqlite --github --yes
```
Run `ars --help` for every option.

### With a coding agent
Paste this into your agent:

> Create a new desktop app from https://github.com/Alvecomm/Alvecomm-rust-starter. Read its `SETUP.md` first and follow it step by step. Ask me the questions in steps 1–3 before changing anything.

### By hand
Follow [`SETUP.md`](SETUP.md). It lists the same steps `ars` runs.

## Working on an app
- `cargo run` starts the app; `cargo test` runs the tests.
- Every change: issue → branch → PR with one `release:*` label → squash merge. The rules for agents (and humans) are in `AGENTS.md`.
- **Releasing is always manual:** GitHub → Actions → **Release** → Run workflow → patch, minor or major. The workflow builds `<app>-windows-x64.exe` with a checksum and publishes a GitHub Release; installed copies of the app offer the update. Agents are told never to release.
- Version rules: most changes are **patch**. **Minor** is for a new capability you'd put in the release headline. **Major** is the move to 1.0, and after that only breaking changes. Details: `.claude/skills/app-workflow/SKILL.md`.
- Run the app from a folder you can write to (for example `%LOCALAPPDATA%\Programs\<app>`), not `Program Files`, so it can update itself.

## Layout
```
src/
  main.rs            startup: logging, panic hook, single instance, window
  app.rs             shell: navigation, banners, update flow
  config.rs          app name, display name, GitHub repo
  settings.rs        settings + migrations (tested)
  updater.rs         GitHub Releases self-update (no UI code)
  logging.rs  paths.rs  single_instance.rs
  ui/                theme.rs, widgets.rs, home.rs, settings.rs
assets/fonts/        Inter (SIL Open Font License)
.claude/skills/      rust-ui, rust-data, app-workflow
.github/             CI, Release, PR template, Dependabot
tools/ars/           the `ars` CLI (removed from generated apps)
```

## License
MIT, see [LICENSE](LICENSE). The bundled Inter font is under the SIL Open Font License, see [assets/fonts/Inter-OFL.txt](assets/fonts/Inter-OFL.txt).
