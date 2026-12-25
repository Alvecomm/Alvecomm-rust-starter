---
name: rust-ui
description: Build or change desktop UI in Rust with egui/eframe: screens, dashboards, cards, forms, tables, charts, theming. Use whenever editing egui/eframe code, adding a view or widget, or adding egui_extras/egui_plot. Pairs with rust-skills (general Rust); this covers UI only.
---

# rust-ui (egui / eframe)

## 1. Match the egui version first
egui breaks its API on most minor releases. Read the `eframe`/`egui` version in `Cargo.toml`, then follow the code already in the project, not memory. Common traps since 0.31:
- `rounding` / `Rounding` became `corner_radius` / `CornerRadius`; `Margin` and `CornerRadius` take integers (`Margin::same(12)`).
- `Frame::none()` became `Frame::new()`; `id_source` became `id_salt`.
- Newer eframe uses `App::ui(&mut self, ui, frame)` instead of `update(ctx, frame)`. Use whichever this version has.
- `egui_extras` and `egui_plot` must depend on the same egui as eframe. Check with `cargo tree -i egui`; two egui versions means a mismatch.

## 2. Structure
- One module per screen under `src/ui/` (e.g. `ui/dashboard.rs`, `ui/settings.rs`), each with a `show(&mut self, ui: &mut egui::Ui)` method or `fn show(state: &mut X, ui: &mut egui::Ui)`. The top-level `App` method only lays out panels and navigation, then hands off to the screen.
- Shared pieces go in `ui/widgets.rs` (cards, badges, buttons) and `ui/theme.rs` (visuals and spacing, applied once at startup). Reuse the project's existing helpers before writing new ones.
- Split a UI file once it grows past ~500 lines. In existing code, move things out a little at a time, only in the code you're already changing.

## 3. Never block the frame
- Never do file, network, DB, SSH or heavy computation inside the UI method. Run it on a thread or tokio task, send results back over a channel, read them with `try_recv` at the start of the frame, and call `ctx.request_repaint()` from the worker after each send.
- Hold UI state as an enum (`Idle / Running { progress } / Done / Failed(msg)`) and draw from that.
- Build view-models (sorted or filtered rows, formatted strings, chart points) when the data changes, not on every frame. Don't clone large `Vec`s per frame.
- Let egui sleep: it redraws only on input or `request_repaint`. Never call `request_repaint()` every frame "just in case"; use `request_repaint_after(..)` for timers and countdowns.
- When a screen feels slow, measure it with `puffin` + `puffin_egui` before optimizing.

## 4. Layout and look
- Design tokens live in `ui/theme.rs`: a fixed palette (bg, surface, border, text, muted, accent, success/warn/danger), 3–4 text sizes, and a spacing scale (4/8/12/16/24). Use only these; no ad hoc colors or sizes in screens.
- Icons from an icon font (`egui-phosphor`), never emoji. Draw them with `theme::icon(..)` as their own piece of text (for a button, a tuple: `Button::new((theme::icon(icon::GEAR), "Settings"))`), never inside a normal string: Inter has glyphs at some icon codepoints and would show a stray character.
- Every screen handles empty, loading and error states, not just the "has data" state.
- One clear heading per screen; secondary text in the muted color. Numbers are right-aligned with thousands separators.
- Animation stays subtle and short (`ctx.animate_bool_with_time`); nothing animates continuously.
- Cards: `Frame::group(ui.style())` or the project's card helper, with `inner_margin` 12–16 and `corner_radius` 8, kept consistent across screens. Spacing values belong in the theme, not as magic numbers scattered through the code.
- Add `TopBottomPanel` and `SidePanel` before `CentralPanel`. Wrap anything that can grow in a `ScrollArea`. Give widgets created in loops a stable `id_salt`.
- For KPI rows that adapt to the window width, use `ui.columns(n, ..)` or `horizontal_wrapped`.

## 5. Tables and charts
- For data lists, use `egui_extras::TableBuilder` with `.striped(true).resizable(true)`, explicit `Column::auto()` / `Column::remainder()`, and a `.header(..)`. For long lists use `body.rows(row_h, n, |row| ..)`, which only draws visible rows. `egui::Grid` is fine for label/value forms.
- Charts use `egui_plot` (`Plot`, `Line`, `BarChart`, `PlotPoints`). Set a fixed `.height(220.0)` and a unique id. Inside cards, turn off `.allow_drag/zoom/scroll(false)` so page scrolling keeps working.

## 6. Forms and UX
- Disable actions that are invalid or already running with `ui.add_enabled(..)`. Show errors next to the field they belong to. Destructive actions need a confirmation. Secret fields use `.password(true)`.

## 7. Settings screen (every app)
- Every app has a Settings screen (`ui/settings.rs`) with at least:
  - **Appearance:** a System / Light / Dark choice, applied with `ctx.set_theme(ThemePreference::..)` (System follows the OS). The theme defines both light and dark palettes.
  - **Updates:** the current version, an auto-check toggle, a **Check now** button and the last check status. The updater is `src/updater.rs`; its design is in `app-workflow` → `references/updater.md`.
  - **About:** the version, an **Open log folder** button and the repo link.
- Settings are one `serde` struct saved as JSON in the config dir (`directories`), with `#[serde(default)]` so new fields never break old files. Save on change, not every frame.

## 8. New app setup (do once, when starting an app)
- `Cargo.toml`: `[profile.release]` with `lto = true`, `codegen-units = 1`, `strip = true`. Keep the default opt-level (or `"s"`); avoid `"z"` if the app compresses, encrypts or crunches data. Don't add `panic = "abort"`: a panic on a worker thread would kill the whole app.
- `main.rs`: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so release builds open without a console window.
- Font: put Inter (or Geist) `.ttf` in `assets/`, load it once at startup via `include_bytes!` and `FontDefinitions`, and put it first in the Proportional family.
- Apply the theme from `ui/theme.rs` once at startup, not every frame.
- `[profile.dev.package."*"] opt-level = 2` so dependencies (egui included) run fast in debug builds while your own code still rebuilds quickly.
- Window: app icon (`ViewportBuilder::with_icon`), a sensible `with_min_inner_size`, and remembered size/position (eframe `persistence` feature).

## 9. Desktop app plumbing
- Log to a file with `tracing` (+ `tracing-appender`) in the app's data dir; release builds have no console.
- Install a panic hook that writes the panic to the log and shows the user a message instead of the window just vanishing.
- Errors: `anyhow` at the app level, `thiserror` for typed errors in modules whose callers must match on them. Users see a plain sentence; the log keeps the full chain.
- Keep domain logic (backup, sync, scheduling, parsing) free of egui so it can have ordinary unit tests.
- Saved files (settings, profiles, app data) carry a `schema_version`. On load, run migrations step by step (v1→v2→v3…), write a backup first (`<file>.v<N>.bak.json`), and give each migration a unit test. Use `#[serde(default)]` so older versions can still read newer files after a rollback.
- Single instance: take a named lock at startup (for example the `single-instance` crate). A second launch tells the running one to show its window (local socket via `interprocess`) and exits. An instance started with `--after-update` waits a few seconds for the lock instead of exiting.
- Keep it lean: `cargo tree -d` for duplicate deps, `cargo bloat --release` for exe size, `cargo audit` for known vulnerabilities.

## 10. Verify
After every UI edit, run `cargo check --message-format=short`. Run `cargo clippy` before finishing. If you changed the layout, run the app and look at it.
