# Contributing

Thanks for helping make the Alvecomm Rust Starter better. Bug reports, docs fixes, tests and new features are all welcome.

## Where to start

- Issues labelled [`good first issue`](https://github.com/Alvecomm/Alvecomm-rust-starter/labels/good%20first%20issue) are small and self-contained.
- [`help wanted`](https://github.com/Alvecomm/Alvecomm-rust-starter/labels/help%20wanted) issues are bigger.
- For anything larger, open an issue first so we can agree on the approach before you write code.

Comment on an issue to say you're taking it, so two people don't do the same work.

## Build and test

You need [Rust](https://rustup.rs) (stable).

```
cargo run                                   # run the starter app
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

For changes to the `ars` CLI, run the same commands in `tools/ars/`, then check that a generated app still builds:

```
cd tools/ars
cargo run -- new test-app --template ../.. --dir <some temp folder> --yes
```

## Pull requests

1. Fork the repo and create a branch named `<type>/<issue>-<short-slug>`, for example `fix/12-settings-save`. Types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`.
2. Keep one change per PR.
3. Give the PR a title in the same style (`fix: settings not saved on exit`). PRs are squash-merged, so the title becomes the commit message.
4. Write `Closes #<issue>` in the description and fill in the template.
5. Make sure fmt, clippy and tests pass. CI on outside PRs starts after a maintainer approves it.

### Code guidelines

The full rules are in [`AGENTS.md`](AGENTS.md) and `.claude/skills/`. The most important ones:

- Never block the UI frame: file, network and database work runs on a background thread.
- Use the design tokens in `src/ui/theme.rs` instead of hard-coded colours and sizes.
- Settings changes need a `schema_version` bump and a tested migration.
- No new dependencies without a reason in the PR description.

Using an AI coding agent is fine. Point it at `AGENTS.md`, and review what it wrote before opening the PR.

## Releases

Releases are made by the maintainer only. Please don't change the version in `Cargo.toml`; the release workflow sets it.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
