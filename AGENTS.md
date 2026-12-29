# AGENTS.md

## Local setup

Requires docker, [uv](https://docs.astral.sh/uv/), npm, Rust, and CMake. Run
from the repo root.

```shell
# fake S3 for image uploads. Add `db` if you don't have postgres on :5432.
docker compose -f docker-compose-dev.yml up --detach s3

# only with your own postgres; the compose one creates it
createdb -U postgres recipeyak

cp backend/.env-example backend/.env
(cd backend && ./s/dev -- migrate)
(cd frontend && npm install)
```

Start each server in its own terminal (or in the background):

```shell
(cd backend && ./s/dev)
(cd frontend && BROWSER=none ./s/dev)
```

Open http://localhost:5173 and sign up with any email. To import a recipe, go
to `/recipes/add` and paste a URL such as
https://cooking.nytimes.com/recipes/1025009-lasagna-soup.

## Breaking API changes

Tabs load the latest UI the next time the user opens another page after a
deploy, but a tab left alone keeps running the old UI. Before removing or
changing an endpoint, deploy a UI that doesn't use it and wait a few days.

Then bump `API_VERSION` in `backend/src/middleware/client_version.rs` in the
change that removes it, and regenerate the schema and client. The API rejects
GET requests from older tabs, which makes them reload.

```shell
(cd backend && ./s/generate-schema)
(cd frontend && ./s/generate-client)
```

Reloading loses unsaved input, so don't bump it for changes older tabs can
handle.

## Tests

```shell
(cd backend && ./s/test)
(cd frontend && ./s/test)
```
