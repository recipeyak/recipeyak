"""
"read" was removed: it behaved exactly like "contributor", so the API no
longer accepts it.
"""

from __future__ import annotations

import pytest
from django.test.client import Client

from recipeyak.models import Membership, Team, User

pytestmark = pytest.mark.django_db


def test_read_level_is_rejected(
    client: Client, user: User, user2: User, team: Team
) -> None:
    membership = team.force_join(user2, level=Membership.CONTRIBUTOR)
    client.force_login(user)

    invite = client.post(
        f"/api/v1/t/{team.pk}/invites/",
        {"emails": ["new@example.com"], "level": "read"},
        content_type="application/json",
    )
    update = client.patch(
        f"/api/v1/members/{membership.pk}/",
        {"level": "read"},
        content_type="application/json",
    )
    create = client.post(
        "/api/v1/t/",
        {"name": "New", "emails": [], "level": "read"},
        content_type="application/json",
    )

    assert invite.status_code == update.status_code == create.status_code == 400
    membership.refresh_from_db()
    assert membership.level == Membership.CONTRIBUTOR
