<p align="center">
  <a href="https://alvecomm.com">
    <img src="./assets/brand/logo.svg" alt="Alvecomm logo" width="120">
  </a>
</p>

<h1 align="center">Alvecomm Rust Starter</h1>

<p align="center">
  <strong>
    A starter for fast, good-looking Rust desktop apps that coding agents can work on reliably from the first commit.
  </strong>
</p>

<p align="center">
  <a href="#create-an-app">Create an app</a>
  ·
  <a href="#what-you-get">What you get</a>
  ·
  <a href="#credits">Credits</a>
  ·
  <a href="#supporting-the-project">Support us</a>
  ·
  <a href="https://github.com/sponsors/Alvecomm">Sponsor</a>
  ·
  <a href="https://alvecomm.com">Website</a>
</p>

<p align="center">
  <img src="./docs/screenshots/home-light.png" alt="Starter app, light theme" width="49%">
  <img src="./docs/screenshots/home-dark.png" alt="Starter app, dark theme" width="49%">
</p>

---

## Why this exists

AI coding agents write Rust quickly, but desktop apps keep running into the same problems:

- egui code written against an older API that no longer compiles
- UI that freezes because file or network work runs inside the frame
- settings and data formats that break between versions
- no update path, no logs, no crash reports
- every agent and model following different conventions

Rules alone only go so far, because an agent can misread a rule, and local models often never load a skill. So this project does two things:

1. **Skills and an `AGENTS.md`** that tell every agent how to build, structure, version and release a Rust desktop app.
2. **A working app that already follows those rules.** It is built, linted, tested and checked in light and dark themes, so agents copy patterns that are known to work instead of interpreting rules from scratch.

It works with Claude Code, OpenCode, Codex, Cursor, Windsurf and local models: anything that reads `AGENTS.md`.

---

## What you get

| Area | Included |
|---|---|
| **App shell** | Sidebar navigation, a Home screen with cards and an empty state, and a Settings screen |
| **Design system** | Light and dark palettes, a spacing scale and text sizes in one file (`src/ui/theme.rs`), the bundled [Inter](https://rsms.me/inter/) font and [Phosphor](https://phosphoricons.com/) icons |
| **Settings** | System / Light / Dark theme, update preferences, About. Saved as JSON with a schema version and tested migrations |
| **Self-update** | Checks GitHub Releases in the background, shows an "update available" banner with release notes, verifies the download with SHA-256, replaces itself, and can **restore the previous version** |
| **Desktop plumbing** | Rotating log files, crash reports shown on the next start, single instance (a second launch focuses the running window), remembered window size and position |
| **Small exe** | About 14 MB (LTO, stripped, OpenGL renderer) |
| **Workflow** | CI (fmt, clippy, tests), a manual **Release** workflow where you pick patch, minor or major, a PR template, release labels, Dependabot |
| **Agent instructions** | `AGENTS.md` (`CLAUDE.md` points to it) plus three skills in `.claude/skills/` that Claude Code and OpenCode load automatically |

### The skills

| Skill | Covers |
|---|---|
| `rust-ui` | egui/eframe: checking the egui version first, one module per screen, never blocking the frame, design tokens, tables and charts, the settings screen, desktop plumbing |
| `rust-data` | Choosing a database ("Who uses this app, and where?" → SQLite or Postgres), sqlx, migrations, money with `rust_decimal`, never `f64`, records that are never edited after posting, audit logs |
| `app-workflow` | Issue → branch → PR → squash merge, release labels, clear patch/minor/major rules, **releases are always triggered by a human**, the updater design |

---

## Create an app

### With the CLI (recommended)

```
cargo install --git https://github.com/Alvecomm/Alvecomm-rust-starter ars
ars new my-app
```

`ars` (Alvecomm Rust Start) asks for a display name, your GitHub owner, and which database fits ("Who uses this app, and where?"), and whether to create the GitHub repo. It then copies the template, renames everything, makes the first commit, and optionally creates the repo with squash-only merges and release labels. To skip the questions:

```
ars new my-app --display-name "My App" --db sqlite --github --yes
```

Run `ars --help` for every option.

### With a coding agent

Paste this into your agent:

> Create a new desktop app from https://github.com/Alvecomm/Alvecomm-rust-starter. Read its `SETUP.md` first and follow it step by step. Ask me the questions in steps 1–3 before changing anything.

### By hand

Click **Use this template** on GitHub, or follow [`SETUP.md`](SETUP.md). It lists the same steps `ars` runs.

---

## Working on an app

- `cargo run` starts the app; `cargo test` runs the tests.
- Every change: issue → branch → PR with one `release:*` label → squash merge. The rules for agents (and humans) are in `AGENTS.md`.
- **Releasing is always manual:** GitHub → Actions → **Release** → Run workflow → patch, minor or major. The workflow builds `<app>-windows-x64.exe` with a checksum and publishes a GitHub Release; installed copies of the app offer the update. Agents are told never to release.
- Version rules: most changes are **patch**. **Minor** is for a new capability you'd put in the release headline. **Major** is the move to 1.0, and after that only breaking changes.
- Run the app from a folder you can write to (for example `%LOCALAPPDATA%\Programs\<app>`), not `Program Files`, so it can update itself.

### Project layout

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
tools/ars/           the ars CLI (removed from generated apps)
```

---

## Credits

This project builds on the work of others:

- **[leonardomso/rust-skills](https://github.com/leonardomso/rust-skills)** by Leonardo Maldonado (MIT): 268 general Rust rules for AI coding agents (ownership, errors, async, API design, performance). This starter started as an extension of it. `rust-skills` covers **how to write good Rust**; the skills here add **how to build, structure and ship a Rust desktop app** (egui UI, data and money, Git/GitHub workflow and releases), and then turn those rules into a tested starter app so the guidance is proven by working code. The skills here are written to be used **together with** `rust-skills`, and we recommend installing it too:
  ```
  npx skills add leonardomso/rust-skills
  ```
- **[egui / eframe](https://github.com/emilk/egui)** by Emil Ernerfeldt and contributors (MIT/Apache-2.0): the immediate-mode GUI this starter is built on.
- **[Inter](https://github.com/rsms/inter)** by Rasmus Andersson and the Inter Project Authors (SIL Open Font License 1.1), bundled in `assets/fonts/`.
- **[Phosphor Icons](https://phosphoricons.com/)** (MIT) via [egui-phosphor](https://github.com/amPerl/egui-phosphor).
- The Rust crates listed in `Cargo.toml` (`self-replace`, `ureq`, `semver`, `sha2`, `tracing`, `keyring` and others), each under its own license.

Please consider supporting these authors too.

---

## Supporting the project

This project is free and open source, and stays that way.

If it saves you time or helps you ship better desktop apps, consider supporting its ongoing development via GitHub Sponsors. Even **$1/month** helps keep it maintained, up to date with new egui releases, and available to everyone.

👉 https://github.com/sponsors/Alvecomm

Other ways to help: star the repository, share it, open issues with feedback, or pick up a [good first issue](https://github.com/Alvecomm/Alvecomm-rust-starter/labels/good%20first%20issue). See [CONTRIBUTING.md](CONTRIBUTING.md) and [SUPPORT.md](SUPPORT.md).

---

## License

MIT, see [LICENSE](LICENSE). You are free to use, modify and distribute it in personal or commercial projects. Apps you create with it are yours, under whatever license you choose. The bundled Inter font keeps its SIL Open Font License ([assets/fonts/Inter-OFL.txt](assets/fonts/Inter-OFL.txt)).

---

## About Alvecomm

Alvecomm builds tools and systems at the intersection of software engineering, automation, and AI-assisted workflows. Learn more at https://alvecomm.com
