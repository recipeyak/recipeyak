from typing import TYPE_CHECKING, Literal

from django.db import models
from django.db.models.manager import Manager
from django.utils.crypto import get_random_string

from recipeyak.models.base import CommonInfo

if TYPE_CHECKING:
    from recipeyak.models.team import Team  # noqa: F401
    from recipeyak.models.user import User  # noqa: F401


# The migrations use this.
def get_random_ical_id() -> str:
    return get_random_string(length=48)


class Membership(CommonInfo):
    ADMIN: Literal["admin"] = "admin"
    CONTRIBUTOR: Literal["contributor"] = "contributor"
    pk: int
    id: int

    MEMBERSHIP_CHOICES = (
        (ADMIN, ADMIN),
        (CONTRIBUTOR, CONTRIBUTOR),
    )

    level = models.CharField(
        max_length=11, choices=MEMBERSHIP_CHOICES, default=CONTRIBUTOR
    )

    team = models.ForeignKey["Team"]("Team", on_delete=models.CASCADE)
    team_id: int
    user = models.ForeignKey["User"]("User", on_delete=models.CASCADE)
    user_id: int

    calendar_sync_enabled = models.BooleanField(
        default=False,
        help_text="When enabled, accept requests that have the valid secret key.",
    )
    calendar_secret_key = models.TextField(
        default=get_random_ical_id,
        help_text="Secret key used to construct the icalendar url.",
    )

    objects = Manager["Membership"]()

    class Meta:
        unique_together = (("user", "team"),)
        db_table = "core_membership"

    # A user is activated once they accept their invite
    is_active = models.BooleanField(default=False)
