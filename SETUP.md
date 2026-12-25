# Setting up a new app from Alvecomm-rust-starter

These are the exact steps `ars new` performs. Follow them by hand, or give this file to a coding agent.

**For agents:** ask the user steps 1–3 before changing anything, run each command, and stop if a command fails. Don't create a GitHub repo unless the user said yes in step 3.

## Before you start
You need Rust (stable), git, and, for step 7, the GitHub CLI `gh` signed in (`gh auth status`).

## 1. Name the app
- **Package name:** lowercase letters, digits and dashes, starting with a letter, e.g. `invoice-desk`.
- **Display name:** shown in the window title, e.g. `Invoice Desk`.
- **GitHub owner:** your user or organisation.

## 2. Choose the database: "Who uses this app, and where?"
| Answer | `Database:` line |
|---|---|
| No stored data beyond settings | `none` |
| One person, one PC (or backups/export to their other PCs) | `SQLite, single user` |
| Several people in one office, on the local network | `Postgres on office LAN (login per user, TLS)` |
| Several people over the internet | `Postgres behind API server (app never holds DB credentials)` |

## 3. GitHub repo now or later? Private (default) or public?

## 4. Copy the template
```
git clone --depth 1 https://github.com/Alvecomm/Alvecomm-rust-starter <package-name>
cd <package-name>
```
Then delete `.git/`, `tools/`, `SETUP.md`, `SUPPORT.md`, `CONTRIBUTING.md`, `.github/FUNDING.yml`, `assets/brand/` and `docs/` (the starter's own tooling and Alvecomm branding).

## 5. Rename
- `Cargo.toml` and `Cargo.lock`: `name = "alvecomm-app"` → `name = "<package-name>"` (only the package's own entry).
- `src/config.rs`: set `APP_NAME` to the package name, `DISPLAY_NAME` to the display name, `ORG` to the owner, and `GITHUB_REPO` to `<owner>/<package-name>`.
- `.github/workflows/release.yml`: `APP: alvecomm-app` → `APP: <package-name>`.
- `.github/workflows/ci.yml`: delete everything from `# starter-only:start` to `# starter-only:end`.
- `AGENTS.md`: delete the `<!-- starter-only -->` block, change the title to `# <Display name>: agent instructions`, and set the `Database:` line from step 2.
- Replace `README.md` with a short README for the new app.

## 6. First commit
```
git init -b main
git add -A
git commit -m "chore: start from Alvecomm-rust-starter"
cargo run
```

## 7. GitHub (only if chosen in step 3)
```
gh repo create <owner>/<package-name> --private --source . --push
gh repo edit <owner>/<package-name> --enable-squash-merge --enable-merge-commit=false --enable-rebase-merge=false --delete-branch-on-merge
gh api -X PATCH repos/<owner>/<package-name> -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY
gh label create release:major -R <owner>/<package-name> -c B60205 --force
gh label create release:minor -R <owner>/<package-name> -c FBCA04 --force
gh label create release:patch -R <owner>/<package-name> -c 0E8A16 --force
gh label create release:none  -R <owner>/<package-name> -c CCCCCC --force
```
Use `--public` instead of `--private` for an open-source app. If your GitHub plan allows it, protect `main` so it requires a PR and the `ci-result` check (it always reports, so docs-only PRs aren't blocked).

## 8. Done
From here, every change follows `AGENTS.md`: issue → branch → PR with a `release:*` label → squash merge. Only you release: GitHub → Actions → Release.
