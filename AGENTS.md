# Alvecomm App: agent instructions

<!-- starter-only:start -->
> **This is the Alvecomm-rust-starter template.** Apps are created from it with `ars new <name>`, which removes this block and fills in the names. When you work on the starter itself, the rules below still apply, plus: keep `tools/ars` working, keep the template building with `cargo build`, and test `ars new --template .` before opening a PR. To set up a new app from this template, follow `SETUP.md`.
<!-- starter-only:end -->

Rust desktop app (egui/eframe), Windows first. These rules apply to every coding agent working in this repo (Claude Code, OpenCode, Codex, local models). Follow them exactly.

Database: none  <!-- or "SQLite, single user" / "Postgres on office LAN" / "Postgres behind API server" -->
Never switch to or add another database without the user's approval.

## Project map
- `src/main.rs`: startup (logging, panic hook, single instance, window).
- `src/app.rs`: app shell: navigation, banners, update flow.
- `src/ui/`: one file per screen (`home.rs`, `settings.rs`), shared `widgets.rs`, design tokens in `theme.rs`.
- `src/settings.rs`: saved settings with `schema_version` and migrations.
- `src/updater.rs`: self-update from GitHub Releases (no UI code).
- `src/config.rs`: app name, display name, GitHub repo.
- `.claude/skills/`: detailed rules (see "More detail" below).

## Never do these
- Never commit or push to `main`. Always work on a branch.
- Never release. That means: no `gh workflow run`, no `git tag`, no `git push --tags`, no `gh release create`, and never change `version` in `Cargo.toml` (it stays `0.0.0`). Only the user releases.
- Never merge a PR unless the user says so.
- Never commit secrets, tokens or `.env` files.
- Never call blocking I/O, network or heavy work inside the egui `ui` method.

## Workflow for every change
1. Work from a GitHub issue. If there is none, create one: `gh issue create`.
2. `git switch main`, `git pull`, then `git switch -c <type>/<issue>-<short-slug>`. Types: feat, fix, refactor, perf, chore, docs.
3. Make small commits. Before pushing, all three must pass:
   - `cargo fmt`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
4. `git push -u origin HEAD`, then `gh pr create`. Title: `<type>: <what changed>`. Body: fill in `.github/pull_request_template.md`, including `Closes #<issue>`.
5. Add exactly one label: `release:none`, `release:patch`, `release:minor` or `release:major` (rules below).
6. After the user merges: `git switch main`, `git pull`. Tell the user once which unreleased changes are waiting and the highest release label among them, and that they can release from GitHub → Actions → Release.

## Release label rules
- `release:none`: users notice nothing (docs, CI, tests, internal refactors).
- `release:patch`: the default. Fixes, performance, UI polish, a new button or option, small additions to an existing feature.
- `release:minor`: a new capability that works end to end (a new screen or module, a new integration). Ask: "Would this be the headline of the release notes?" If not, use patch.
- `release:major`: only breaking changes after 1.0 (old saved data unreadable with no migration, a removed feature). Never suggest 1.0; the user decides that.
- When unsure, pick the lower level and explain why in the PR.

## Code rules
- Before writing egui code, check the egui version in `Cargo.toml` and copy the patterns already in `src/ui/`. egui's API changes between versions.
- One screen per file in `src/ui/`. Shared widgets in `src/ui/widgets.rs`, colors and spacing in `src/ui/theme.rs`. Use only theme values.
- Icons: draw them with `theme::icon(icon::NAME)` as their own piece of text; for a button use a tuple, `egui::Button::new((theme::icon(icon::GEAR), "Settings"))`. Never put an icon inside a normal string.
- Slow work runs on a background thread and sends results over a channel; the UI reads them with `try_recv` (see `src/app.rs`).
- Saved settings and data have a `schema_version`; when you change their format, add a migration and a test (see `src/settings.rs`).
- Money: never use `f32` or `f64` for money, prices, rates or decimal quantities. Use `rust_decimal::Decimal`. In SQLite, store money as `i64` cents. Every amount has a currency code.
- Database: all SQL lives in `src/db/`. Writes that touch several rows use one transaction. Posted financial records are never updated or deleted; corrections are new reversing entries.
- Schema changes are new files in `migrations/`. Never edit a migration that was already released. After changing queries, run `cargo sqlx prepare` and commit `.sqlx/`.
- Business logic stays free of egui and has unit tests.

## More detail
Read these when the task touches them (Claude Code and OpenCode also load them as skills):
- UI rules: `.claude/skills/rust-ui/SKILL.md`
- Workflow and versioning: `.claude/skills/app-workflow/SKILL.md`
- Updater design: `.claude/skills/app-workflow/references/updater.md`
- Database and money: `.claude/skills/rust-data/SKILL.md`
