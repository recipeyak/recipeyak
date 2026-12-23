"""
Django only runs the migrations. The API is in `backend-rs`.
"""

import dj_database_url

from recipeyak.patches import patch_django

patch_django()

# Required by Django, but nothing here signs anything.
SECRET_KEY = "unused"

INSTALLED_APPS = [
    "django.contrib.auth",
    # django.contrib.auth requires we also have django.contrib.contenttypes :/
    "django.contrib.contenttypes",
    # has the migrations for the sessions table
    "user_sessions",
    "recipeyak.django.app.CoreConfig",
    "django.contrib.postgres",
]

DEFAULT_AUTO_FIELD = "django.db.models.AutoField"

AUTH_USER_MODEL = "recipeyak.User"

DATABASES = {"default": dj_database_url.config()}

TIME_ZONE = "UTC"

USE_TZ = True
