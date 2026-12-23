# backend

Django models and migrations for the database. The API is in `../backend-rs`.

## development

```bash
# install dependencies.
uv sync

# restore production backup from s3.
s/db_download_backup

# Copy env, which the API also uses. Borrow a full .env from an existing
# developer. Set your DATABASE_URL to the URL from s/db_download_backup.
cp .env-example .env

# after changing a model
./.venv/bin/python manage.py makemigrations
./.venv/bin/python manage.py migrate
```

Then update the API's copy of the schema, see
[Tests](../backend-rs/README.md#tests).
