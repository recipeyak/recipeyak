from __future__ import annotations

from typing import TYPE_CHECKING

from django.db import models

from recipeyak.models.base import CommonInfo

if TYPE_CHECKING:
    from recipeyak.models.calendar import Calendar  # noqa: F401
    from recipeyak.models.recipe import Recipe  # noqa: F401
    from recipeyak.models.team import Team  # noqa: F401
    from recipeyak.models.user import User  # noqa: F401


class ScheduledRecipe(CommonInfo):
    id = models.AutoField(primary_key=True)

    recipe = models.ForeignKey["Recipe"]("Recipe", on_delete=models.CASCADE)
    recipe_id: int

    on = models.DateField(help_text="day when recipe is scheduled")
    team = models.ForeignKey["Team"](
        "Team", on_delete=models.CASCADE, blank=True, null=True
    )
    team_id: int | None
    created_by = models.ForeignKey["User"](
        "User", on_delete=models.CASCADE, null=True, related_name="+"
    )

    calendar = models.ForeignKey["Calendar"](
        "Calendar", on_delete=models.PROTECT, blank=True, null=True
    )
    calendar_id: int | None

    class Meta:
        db_table = "core_scheduledrecipe"
        ordering = ["-on"]  # noqa: RUF012
        indexes = [  # noqa: RUF012
            # calendar views query a date range of a given calendar
            models.Index(
                fields=["calendar", "on"], name="scheduled_recipe_calendar_on"
            ),
        ]
