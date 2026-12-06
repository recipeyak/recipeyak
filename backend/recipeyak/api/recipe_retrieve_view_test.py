from datetime import date

import pytest
from django.test.client import Client

from recipeyak.models import Recipe, User
from recipeyak.models.team import Team

pytestmark = pytest.mark.django_db


def test_accessing_recipes(
    client: Client, user: User, recipe: Recipe, user2: User, team: Team
) -> None:
    """
    ensure a user can only access their own recipes
    """
    client.force_login(user)

    recipe.team = team
    recipe.save()

    res = client.get(f"/api/v1/recipes/{recipe.id}/")
    assert res.status_code == 200

    client.force_login(user2)

    res = client.get(f"/api/v1/recipes/{recipe.id}/")
    assert res.status_code == 404

    client.logout()

    res = client.get(f"/api/v1/recipes/{recipe.id}/")
    assert res.status_code == 403


def test_schedules_are_all_of_the_teams_newest_first(
    client: Client, user: User, recipe: Recipe, team: Team, empty_team: Team
) -> None:
    for on in [date(1776, 1, 1), date(1776, 3, 1), date(1776, 2, 1)]:
        recipe.schedule(on=on, user=user, team=team)
    # from another team, which shouldn't happen, but isn't the recipe's
    recipe.schedule(on=date(1776, 4, 1), user=user, team=empty_team)
    client.force_login(user)

    res = client.get(f"/api/v1/recipes/{recipe.id}/")

    assert res.status_code == 200
    assert [s["on"] for s in res.json()["schedules"]] == [
        "1776-03-01",
        "1776-02-01",
        "1776-01-01",
    ]
