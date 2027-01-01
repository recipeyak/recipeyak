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

## Tests

```shell
(cd backend && ./s/test)
(cd frontend && ./s/test)
(cd apple && ./s/test)
```

## Apple apps

Requires Xcode 27. Debug builds use the local servers at
http://localhost:5173, and release builds use https://recipeyak.com. To use
another server, pass `RECIPEYAK_URL=...` to `./s/build`.

```shell
(cd apple && ./s/build && ./s/lint)
```

`./s/build` doesn't sign, so it only checks that the apps compile. The app and
its extensions share the session in the keychain, which needs a signed build.
Run the RecipeYak scheme from Xcode for that.
