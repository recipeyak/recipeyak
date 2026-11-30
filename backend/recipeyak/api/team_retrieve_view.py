from __future__ import annotations

import pydantic
from django.shortcuts import get_object_or_404

from recipeyak.api.base.decorators import endpoint
from recipeyak.api.base.request import AuthedHttpRequest
from recipeyak.api.base.serialization import Params
from recipeyak.api.team_delete_view import get_teams


class TeamRetrieveResponse(pydantic.BaseModel):
    id: int
    name: str


class TeamRetrieveParams(Params):
    team_id: int


@endpoint()
def team_retrieve_view(
    request: AuthedHttpRequest, params: TeamRetrieveParams
) -> TeamRetrieveResponse:
    team = get_object_or_404(get_teams(request.user), pk=params.team_id)
    return TeamRetrieveResponse(id=team.id, name=team.name)
