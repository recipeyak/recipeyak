from __future__ import annotations

from typing import TYPE_CHECKING

from django.contrib.auth.models import AbstractBaseUser
from django.db import models

from recipeyak.models.membership import Membership

if TYPE_CHECKING:
    from django.db.backends.base.base import BaseDatabaseWrapper
    from django.db.models.manager import RelatedManager

    from recipeyak.models.calendar import Calendar  # noqa: F401
    from recipeyak.models.scheduled_recipe import ScheduledRecipe
    from recipeyak.models.team import Team  # noqa: F401
    from recipeyak.models.upload import Upload  # noqa: F401


class CIEmailField(models.EmailField[str]):
    """
    Django deprecated its postgres citext fields in 4.2 and removed them in
    5.1, in favor of non deterministic collations, but our column is still
    citext, which is what makes email lookups case insensitive.
    """

    def db_type(self, connection: BaseDatabaseWrapper) -> str:
        return "citext"


class User(AbstractBaseUser):
    """Custom user model that only requires an email and password"""

    pk: int
    id = models.AutoField(primary_key=True)

    email = CIEmailField(unique=True)
    name = models.TextField(null=True)

    created = models.DateField(auto_now_add=True)
    last_updated = models.DateField(auto_now=True)

    theme_day = models.TextField(db_column="theme", default="light")
    theme_night = models.TextField(default="dark")
    theme_mode = models.TextField(default="single")

    # TODO: this shouldn't be null, need to update the data in prod first
    schedule_team = models.ForeignKey["Team"](
        "Team",
        null=True,
        blank=True,
        help_text="default team selected for scheduled view.",
        on_delete=models.SET_NULL,
        related_name="+",
    )
    schedule_team_id: int | None

    pinned_calendar = models.ForeignKey["Calendar"](
        "Calendar", on_delete=models.SET_NULL, null=True, blank=True
    )
    pinned_calendar_id: int | None

    profile_upload = models.ForeignKey["Upload"](
        "Upload", related_name="+", on_delete=models.SET_NULL, null=True
    )
    profile_upload_id: int | None

    # required by django.contrib.auth
    USERNAME_FIELD = "email"

    class Meta:
        db_table = "core_myuser"

    scheduled_recipes: RelatedManager[ScheduledRecipe]
    membership_set: RelatedManager[Membership]
