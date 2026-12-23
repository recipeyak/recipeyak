# backend-rs

The API and its database migrations.

Building needs CMake and libclang, for the BoringSSL that `wreq` uses to import
recipes: `brew install cmake`. On x86, it also needs NASM for the AVIF decoder.

```sh
cp .env-example .env
./s/dev -- migrate
./s/dev
curl -b sessionid=... 'localhost:8001/api/v1/calendar/?start=2026-09-06&end=2026-10-24'
```

Env vars, all prefixed with `RECIPEYAK_RS_`: `DATABASE_URL`, `STORAGE_HOSTNAME`,
`STORAGE_BUCKET_NAME`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`,
`AWS_ENDPOINT_URL` and `STORAGE_URL` (for a fake S3 in development),
`ABLY_API_KEY` (realtime updates are skipped when unset),
`ALGOLIA_APPLICATION_ID`, `ALGOLIA_SEARCH_ONLY_API_KEY`,
`IMAGE_TRANSFORM_FORMAT` (`imgix` or `twicpics`, the default), `PORT` (default
8001), `LOG` (a `tracing` filter, default `info`), `SENTRY_DSN`,
`SENTRY_RELEASE`, `SENTRY_ENVIRONMENT` (Sentry is disabled when `SENTRY_DSN` is
unset), `DJANGO_SECRET_KEY` (signs password reset tokens),
`EMAIL_HOST`, `EMAIL_PORT` (default 587), `EMAIL_HOST_USER`,
`EMAIL_HOST_PASSWORD`, and `TURNSTILE_SECRET_KEY`. With `DEBUG` set to `1` it
uses a development key and logs emails instead of sending them.

## Background jobs

They're subcommands of the server's binary, run in production by the services in
`infra/systemd-services/`:

```sh
./s/dev -- remove-old-checklists
./s/dev -- backfill-image-placeholders
./s/dev -- sync-search  # sends Algolia recipes as they change
./s/dev -- sync-search --all  # sends every recipe, then exits
```

`sync-search` also needs `RECIPEYAK_RS_ALGOLIA_ADMIN_API_KEY`. All but the
continuous `sync-search` report to cron monitors in Sentry, whose schedules are
in `src/main.rs`. A new monitor has to be connected to an alert in Sentry.

## Migrations

SQL files in `migrations/`, applied in order by `recipeyak migrate` using
[sqlx](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html). Deploys run it
before starting the new server, so the old one must keep working afterwards.

To add one, create `migrations/<next number>_<name>.sql`, then run:

```sh
./s/dev -- migrate
./s/generate-queries
```

Each file runs in a transaction. For `CREATE INDEX CONCURRENTLY`, which can't,
make `-- no-transaction` the first line and put nothing else in the file. Don't
edit a migration once it's deployed: `migrate` fails if an applied one changed.

`./s/db_download_backup` restores the latest production backup locally.

## Adding an endpoint

1. Write its SQL in `queries/` and run `./s/generate-queries`.
2. Add a handler in `src/routes/<area>/<name>.rs` with a `#[utoipa::path]`.
   The UI's client function is named after its `operation_id`. Take `Json`,
   `Path` and `Params` from `crate::extract`, and `db: Db` after any `User`,
   `Team` or `Calendar`. Use `db.transaction()` for multi-statement writes.
3. Register it in `router()` in `src/routes/<area>/mod.rs`. Handlers that
   share a path go in the same `routes!(...)`. A new area also needs a
   `.merge(<area>::router())` in `src/routes/mod.rs`.
4. Run `./s/generate-schema`, then `../frontend/s/generate-client` to update
   the UI's API client. `tests/api_schema.rs` fails until you do.
5. Add integration tests in `tests/<name>.rs`. Most start with
   `let Setup { db, account, app } = setup().await;`, which logs `app` in as
   `account`.

Response types shared between routes, or with realtime messages, go in
`src/serializers/`.

## Queries

SQL lives in `queries/`. [Cornucopia](https://github.com/cornucopia-rs/cornucopia)
type-checks it against `migrations/` and generates the `cornucopia/` crate.
Nullable result columns must be marked with `?` in the `--!` annotation.
Call queries that take more than one parameter with
`.params(&db, &FooParams { ... })` (import `cornucopia::client::Params as _`)
rather than `.bind(...)`, so arguments of the same type can't be swapped.
After changing a query or adding a migration, regenerate it:

```sh
cargo install cornucopia --version 1.0.1 --locked
./s/generate-queries
```

## Tests

Integration tests in `tests/` run the app against a fresh Postgres database
per test, created on the `RECIPEYAK_RS_DATABASE_URL` server (default
`postgres://postgres@localhost:5432/postgres`) from a template with the
migrations applied:

```sh
./s/test
```
