# backend-rs

A Rust reimplemention of the API.

Building needs CMake and libclang, for the BoringSSL that `wreq` uses to import
recipes: `brew install cmake`. On x86, it also needs NASM for the AVIF decoder.

```sh
./s/dev  # loads env vars from ../backend/.env
curl -b sessionid=... 'localhost:8001/api/v1/calendar/?start=2026-09-06&end=2026-10-24'
```

Env vars, all prefixed with `RECIPEYAK_RS_`: `DATABASE_URL`, `STORAGE_HOSTNAME`,
`STORAGE_BUCKET_NAME`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`,
`AWS_ENDPOINT_URL` (for a fake S3 in development),
`ABLY_API_KEY` (realtime updates are skipped when unset),
`ALGOLIA_APPLICATION_ID`, `ALGOLIA_SEARCH_ONLY_API_KEY`,
`IMAGE_TRANSFORM_FORMAT` (`imgix` or `twicpics`, the default), `PORT` (default
8001), `LOG` (a `tracing` filter, default `info`), `SENTRY_DSN`,
`SENTRY_RELEASE`, `SENTRY_ENVIRONMENT` (Sentry is disabled when `SENTRY_DSN` is
unset), `DJANGO_SECRET_KEY` (has to match Django's for sessions to work in both),
`EMAIL_HOST`, `EMAIL_PORT` (default 587), `EMAIL_HOST_USER`,
`EMAIL_HOST_PASSWORD`, and `TURNSTILE_SECRET_KEY`. With `DEBUG` set to `1` it
uses Django's development key and logs emails instead of sending them.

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

## Porting an endpoint

1. Write its SQL in `queries/` and run `./s/generate-queries`.
2. Add a handler in `src/routes/<area>/<name>.rs` with a `#[utoipa::path]`
   that matches the Django view's path and `operation_id`. Take `Json`,
   `Path` and `Params` from `crate::extract`, and `db: Db` after any `User`,
   `Team` or `Calendar`. Use `db.transaction()` for multi-statement writes.
3. Register it in `router()` in `src/routes/<area>/mod.rs`. Handlers that
   share a path go in the same `routes!(...)`. A new area also needs a
   `.merge(<area>::router())` in `src/routes/mod.rs`.
4. Add it to the `$api_upstream` map in `infra/nginx/recipeyak.conf`.
   `tests/routing.rs` fails until you do.
5. Run `./s/generate-schema`, then `../backend/s/generate-client` to update
   the UI's API client. `tests/api_schema.rs` fails until you do. The Vite dev
   server routes to backend-rs based on this schema.
6. Add integration tests in `tests/<name>.rs`. Most start with
   `let Setup { db, account, app } = setup().await;`, which logs `app` in as
   `account`.

Response types shared between routes, or with realtime messages, go in
`src/serializers/`.

## Queries

SQL lives in `queries/`. [Cornucopia](https://github.com/cornucopia-rs/cornucopia)
type-checks it against `tests/schema/` and generates the `cornucopia/` crate.
Nullable result columns must be marked with `?` in the `--!` annotation.
Call queries that take more than one parameter with
`.params(&db, &FooParams { ... })` (import `cornucopia::client::Params as _`)
rather than `.bind(...)`, so arguments of the same type can't be swapped.
After changing a query or the schema, regenerate it:

```sh
cargo install cornucopia --version 1.0.1 --locked
./s/generate-queries
```

## Tests

Integration tests in `tests/` run the app against a fresh Postgres database
per test, created on the `RECIPEYAK_RS_DATABASE_URL` server (default
`postgres://postgres@localhost:5432/postgres`) from a template loaded with
`tests/schema/`:

```sh
./s/test
```

`tests/schema/0001_schema.sql` is generated from the Django migrations. After
adding a migration, regenerate it with a `pg_dump` matching the server version:

```sh
PG_DUMP=/Applications/Postgres.app/Contents/Versions/16/bin/pg_dump ./s/generate-test-schema
./s/generate-queries
```
