"""
Only active admins can invite, and a membership that's still an invite (not
accepted, or declined) grants nothing.

Before this, any user could invite themselves to any team as an admin, and
the pending invite was enough to pass the admin check on team update, whose
`force_join_admin` then made them an active admin.
"""

from __future__ import annotations

import json

import pytest
from django.test.client import Client

from recipeyak.models import Invite, Membership, Team, User

pytestmark = pytest.mark.django_db


def invite(client: Client, team: Team, email: str, level: str = "admin") -> int:
    return client.post(
        f"/api/v1/t/{team.pk}/invites/",
        {"emails": [email], "level": level},
        content_type="application/json",
    ).status_code


def test_admin_can_invite(client: Client, user: User, team: Team) -> None:
    client.force_login(user)

    assert invite(client, team, "new@example.com", level="contributor") == 200

    membership = Membership.objects.get(team=team, user__email="new@example.com")
    assert membership.level == "contributor"
    assert not membership.is_active


def test_non_member_cannot_invite(client: Client, user2: User, team: Team) -> None:
    client.force_login(user2)

    assert invite(client, team, user2.email) == 404

    assert not Membership.objects.filter(team=team, user=user2).exists()


def test_missing_team_is_not_found(client: Client, user: User) -> None:
    client.force_login(user)

    assert invite(client, Team(pk=999_999), "new@example.com") == 404


@pytest.mark.parametrize("level", [Membership.CONTRIBUTOR, Membership.READ_ONLY])
def test_non_admin_member_cannot_invite(
    client: Client, user2: User, team: Team, level: str
) -> None:
    team.force_join(user2, level=level)  # type: ignore[arg-type]
    client.force_login(user2)

    assert invite(client, team, "new@example.com") == 403

    assert not User.objects.filter(email="new@example.com").exists()


@pytest.fixture
def invited_admin(client: Client, user: User, user2: User, team: Team) -> User:
    """`user2` with an admin invite to `team` they haven't accepted."""
    client.force_login(user)
    assert invite(client, team, user2.email) == 200
    return user2


def test_pending_invite_is_not_admin(
    client: Client, user: User, invited_admin: User, team: Team
) -> None:
    client.force_login(invited_admin)
    url = f"/api/v1/t/{team.pk}/"
    owner = Membership.objects.get(team=team, user=user)

    assert client.get(url).status_code == 404
    assert (
        client.patch(url, {"name": "Taken"}, content_type="application/json")
    ).status_code == 404
    assert client.delete(url).status_code == 404
    assert invite(client, team, "friend@example.com") == 404
    assert (
        client.patch(
            f"/api/v1/members/{owner.pk}/",
            {"level": "read"},
            content_type="application/json",
        )
    ).status_code == 403
    assert client.delete(f"/api/v1/members/{owner.pk}/").status_code == 403

    team.refresh_from_db()
    assert team.name == "Recipe Yak Team"
    assert not Membership.objects.get(team=team, user=invited_admin).is_active
    owner.refresh_from_db()
    assert owner.level == "admin"


def test_declined_invite_is_not_admin(
    client: Client, invited_admin: User, team: Team
) -> None:
    client.force_login(invited_admin)
    invite_id = Invite.objects.get(membership__user=invited_admin).pk
    assert (
        client.post(
            f"/api/v1/invites/{invite_id}/decline/", {}, content_type="application/json"
        ).status_code
        == 200
    )

    res = client.patch(
        f"/api/v1/t/{team.pk}/", {"name": "Taken"}, content_type="application/json"
    )

    assert res.status_code == 404


def test_accepted_invite_is_admin(
    client: Client, invited_admin: User, team: Team
) -> None:
    client.force_login(invited_admin)
    invite_id = Invite.objects.get(membership__user=invited_admin).pk
    assert (
        client.post(
            f"/api/v1/invites/{invite_id}/accept/", {}, content_type="application/json"
        ).status_code
        == 200
    )

    res = client.patch(
        f"/api/v1/t/{team.pk}/", {"name": "Renamed"}, content_type="application/json"
    )

    assert res.status_code == 200
    assert res.json()["name"] == "Renamed"


def test_ably_token_excludes_pending_invites(
    client: Client, invited_admin: User, team: Team
) -> None:
    client.force_login(invited_admin)
    own_team_id = invited_admin.schedule_team_id

    res = client.get("/api/v1/auth/ably/")

    assert res.status_code == 200
    assert json.loads(res.json()["capability"]) == {
        f"team:{own_team_id}:*": ["presence", "subscribe"]
    }
