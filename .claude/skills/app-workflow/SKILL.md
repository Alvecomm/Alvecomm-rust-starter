---
name: app-workflow
description: Git, GitHub and release workflow for our apps. Use when creating a new app/repo, starting or finishing a feature or fix (branch, PR, merge), deciding a change's version impact, or when a release or version number comes up. Also use when building or changing the in-app updater, or editing a repo's AGENTS.md/CLAUDE.md.
---

# App workflow

## Hard rule: releases are the user's
Never run the Release workflow, create tags, create GitHub releases, or change the `version` in `Cargo.toml`. That means no `gh workflow run release*`, `git tag`, `git push --tags` or `gh release create`. You may **remind** the user that unreleased changes are waiting and **suggest** a bump level. The user decides and triggers it.

## 1. New app setup (once)
This repo was created from [Alvecomm-rust-starter](https://github.com/Alvecomm/Alvecomm-rust-starter). It already contains the settings screen, updater, logging, single instance, the CI and Release workflows, the PR template, the Dependabot config, `AGENTS.md` and `CLAUDE.md`. Setup is `ars new <name>`; the starter's `SETUP.md` lists the same steps for doing it by hand. After setup:
- Check that the `Database:` line in `AGENTS.md` matches the user's answer to "Who uses this app, and where?" (`rust-data` §1).
- `Cargo.toml` has `version = "0.0.0"` and stays that way forever; the Release workflow stamps the real version at build time.
- `AGENTS.md` is the single instruction file for every agent (OpenCode, local models, Claude); `CLAUDE.md` only contains `@AGENTS.md`. Keep `AGENTS.md` self-contained, because weaker models may never load a skill. When workflow or code rules change, update it in the same PR.
- If the repo was created without `--github`, the GitHub steps are:
  - `gh repo create <owner>/<name> --private --source . --push`
  - `gh repo edit --enable-squash-merge --enable-merge-commit=false --enable-rebase-merge=false --delete-branch-on-merge`
  - `gh api -X PATCH repos/{owner}/{repo} -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY`
  - Labels: `release:major` (B60205), `release:minor` (FBCA04), `release:patch` (0E8A16), `release:none` (CCCCCC).
  - If the plan allows it, protect `main`: require a PR and the `ci-result` check (it always reports, so docs-only PRs aren't blocked).

## 2. Every feature or fix
1. **Issue first.** Work from a GitHub issue; if there is none, create one with `gh issue create`. Larger plans go through `to-spec` and `to-tickets`.
2. **Branch:** `git switch main && git pull`, then `git switch -c <type>/<issue>-<slug>` (for example `feat/12-settings-screen`). Types: `feat`, `fix`, `refactor`, `perf`, `chore`, `docs`. One module or feature per branch. Never commit to `main`.
3. **Commits:** small and focused. Before pushing, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
4. **PR:** `gh pr create`. The title is `<type>: <what changed>`, since it becomes the squash commit and appears in the release notes. Fill in the template: summary, `Closes #N`, how it was tested, and the release impact. Add exactly one `release:*` label using the criteria in §3.
5. **Merge** only when the user says so: `gh pr merge --squash --delete-branch`. Then `git switch main && git pull`.
6. **After the merge, remind once:** list the merged PRs since the last tag (`git describe --tags --abbrev=0`, falling back to v0.0.0), give the highest release label among them, and add: "You can release when ready: GitHub → Actions → Release → Run workflow → <level>." Don't repeat the reminder until another PR is merged.

## 3. Version impact criteria
The version is `MAJOR.MINOR.PATCH`, starting at 0.0.0. Judge what the **user** of the app experiences, not how much code changed.

**none:** nothing a user of the app would notice. Docs, CI, tests, tooling, and internal refactors that change no behavior.

**patch (0.0.x):** the default, and most PRs land here.
- Bug fixes, crash fixes, performance improvements.
- UI polish: layout, colors, wording, icons, a new button, a filter or sort option on an existing screen.
- Small additions to an existing feature (one more option or field, one helper function).
- Dependency updates and refactors that change behavior only slightly.

**minor (0.x.0):** a new capability a user would name when describing what the app can do.
- A new screen or module that works end to end (scheduled backups, restore, multi-site support).
- A new integration or data source.
- A significant rework of an existing feature that changes how people use it.
- Test: "Would this be the headline of the release notes?" If not, it is a patch.

**major (x.0.0):**
- **1.0.0** is the user's call: the app does what it was originally built for and is trusted for real daily use. Never suggest it just because a lot of work has shipped.
- After 1.0, a major bump means a **breaking** change: saved data or config that older versions can't read and that has no automatic migration, a removed feature, or a workflow users must relearn.

**Combining:** a release takes the **highest** label among its PRs. Many patches do not add up to a minor, though the user may choose one anyway. When unsure between two levels, suggest the lower one and say why.

## 4. How releases and updates work
- The user runs **Actions → Release** and picks patch, minor or major. The workflow reads the last `v*` tag (none means 0.0.0), bumps it, stamps that version into `Cargo.toml` in CI only, builds, and publishes a GitHub Release with `<APP_NAME>-windows-x64.exe`, its `.sha256` file, and notes generated from the PR titles.
- The app checks the latest release at startup (at most once a day) and when **Check for updates** is clicked. It shows the notes, and on the user's OK it downloads the exe, checks the checksum, replaces itself (keeping the previous exe for rollback) and restarts. The updater lives in `src/updater.rs`; read `references/updater.md` before changing it.
- Apps are per-user and portable: they run from `%LOCALAPPDATA%\Programs\<APP_NAME>\`, never from `Program Files`, where the app can't replace itself without admin rights.
- A format change to saved data that ships with an automatic migration is not a breaking change, so it doesn't need a major bump.
