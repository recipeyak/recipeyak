from __future__ import annotations

from typing import TYPE_CHECKING

from django.db import models
from django.db.models.manager import Manager

from recipeyak.models.base import CommonInfo
from recipeyak.models.membership import Membership
from recipeyak.models.scheduled_recipe import ScheduledRecipe

if TYPE_CHECKING:
    from django.db.models.manager import RelatedManager

    from recipeyak.models.recipe import Recipe


class Team(CommonInfo):
    id = models.AutoField(primary_key=True)
    name = models.CharField(max_length=255)

    objects = Manager["Team"]()

    recipe_set: RelatedManager[Recipe]

    class Meta:
        db_table = "core_team"

    membership_set: RelatedManager[Membership]
    scheduledrecipe_set: RelatedManager[ScheduledRecipe]
