from typing import Literal

import pydantic
from django.db import transaction

from recipeyak.api.base.decorators import endpoint
from recipeyak.api.base.exceptions import APIError
from recipeyak.api.base.request import AuthedHttpRequest
from recipeyak.api.base.serialization import Params
from recipeyak.api.team_delete_view import is_team_admin
from recipeyak.models import get_team_by_id
from recipeyak.models.invite import Invite


class InviteCreateParams(Params):
    emails: list[str]
    level: Literal["admin", "contributor", "read"]
    team_id: int


class InviteCreateResponse(pydantic.BaseModel):
    invite_ids: list[int]


@endpoint()
def invite_create_view(
    request: AuthedHttpRequest, params: InviteCreateParams
) -> InviteCreateResponse:
    """
    for creating, we want: level, user_id
    for response, we want: id, user data, team
    We want id, user object, and team data response
    need to use to_representation or form_represenation
    """
    team = get_team_by_id(user_id=request.user.id, team_id=params.team_id)
    if not is_team_admin(team_id=team.id, user_id=request.user.id):
        raise APIError(
            code="insufficient_permissions",
            message="Must be a team admin to invite members.",
            status=403,
        )
    with transaction.atomic():
        invite_ids = list[int]()
        for email in params.emails:
            if email and not team.invite_exists(email):
                invite = Invite.objects.create_invite(
                    email=email, team=team, level=params.level, creator=request.user
                )
                invite_ids.append(invite.id)
    return InviteCreateResponse(invite_ids=invite_ids)
