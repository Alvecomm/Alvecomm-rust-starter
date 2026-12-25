---
name: rust-data
description: Databases, persistence and money handling in our Rust apps (sqlx with SQLite or Postgres, migrations, rust_decimal). Use when choosing a database, adding storage or a schema, writing SQL or migrations, or handling money, prices, taxes, invoices or ledgers.
---

# rust-data

## 1. Choose the database (ask once, at app setup or the first time the app needs storage)
Ask the user: "Who uses this app, and where?" Then:
- **One person, one PC** → SQLite (a file in the app's data dir, nothing to install).
- **One person, several of their own PCs or wants backups** → SQLite, plus a backup/export feature. A sync server can come later.
- **Several people in one office on the LAN** → Postgres on an office server. The app connects directly with a login per user, over TLS.
- **Several people over the internet** → Postgres behind an API server (for example axum). The desktop app never holds database credentials.
- **"Local now, maybe cloud later"** → if cloud is likely within months, start with Postgres and an API. Otherwise use SQLite and keep all SQL in `src/db/` so a later move stays contained. Switching later means rewriting queries; it is not free.

Record the decision in the repo's `AGENTS.md`, for example `Database: SQLite, single user`. Never mix databases in one app.

## 2. sqlx basics
- Use `sqlx` with only the features you need: `runtime-tokio`, `sqlite` or `postgres`, `macros`, `migrate`, `chrono`, plus `rust_decimal` for Postgres.
- Prefer the checked macros `query!` / `query_as!`. Run `cargo sqlx prepare` after changing queries and commit the `.sqlx/` folder; CI builds with `SQLX_OFFLINE=true`.
- All SQL lives in `src/db/` (one file per area, such as `db/invoices.rs`). The UI and the rest of the app call functions there and never write SQL.
- Create one pool at startup. Database calls run on tokio and reach the UI over a channel (see `rust-ui` §3), never inside the UI method.
- Connection strings and passwords come from settings or the OS keyring, never from source code.

## 3. SQLite setup
- `SqliteConnectOptions`: `create_if_missing(true)`, `journal_mode(Wal)`, `foreign_keys(true)`, `synchronous(Normal)`, `busy_timeout(5s)`.
- Keep the database file in the data dir (`directories`), never next to the exe.
- Backups: run `VACUUM INTO '<backup path>'` before migrations and once a day, keeping the last ~7 copies. Settings has **Back up now** and **Restore from backup**.
- Keep write transactions short, because SQLite allows one writer at a time.

## 4. Migrations
- Keep migrations in `migrations/`, create them with `sqlx migrate add <name>`, and run them at startup with the embedded `sqlx::migrate!()`, after the backup.
- Never edit a migration that has been released. sqlx checksums them, so add a new migration instead.
- Every migration gets a test that runs it on a database populated with the previous schema.

## 5. Money
- Never use `f32`/`f64` for money, quantities with decimals, or rates. Use `rust_decimal::Decimal` in Rust.
- Storage: in Postgres, `NUMERIC(19,4)` mapped to `Decimal`. In SQLite, `INTEGER` minor units (`i64` cents), converted to and from `Decimal` only in one `money` module.
- Every amount has an ISO 4217 currency code. Never add amounts in different currencies.
- Round only at defined points (line total, tax, document total) with an explicit `RoundingStrategy`, usually `MidpointAwayFromZero` for invoices. Check local tax rules, and note the strategy in code.
- Documents store the tax rate and the computed amounts. Never recompute old invoices with today's rates or prices.

## 6. Integrity
- Every multi-row write (an invoice and its lines, a payment and its ledger entries) happens in one transaction.
- Financial records are never updated or deleted after they're posted. Fix mistakes with a reversing entry or by voiding the record (a status change), never `DELETE`.
- For accounting, use double entry: each transaction's lines sum to zero. Enforce that in code and test it.
- Keep an audit log table (who, when, which record, old and new values) for every change to financial data.
- Put rules in the schema: `NOT NULL`, `CHECK` (for example `amount <> 0`), foreign keys, `UNIQUE` invoice numbers.
- Store timestamps in UTC and show them in local time. Use UUIDv7 ids if sync between machines is likely, otherwise integer ids.

## 7. Tests
- Use `#[sqlx::test]`, which gives each test a fresh database (SQLite or Postgres) with migrations applied.
- Test money with edge cases: rounding at .5, zero, negative amounts or refunds, large totals, many lines.
