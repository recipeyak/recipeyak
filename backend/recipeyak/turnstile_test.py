from typing import Any
from unittest.mock import patch

import httpx
import pytest

from recipeyak import config
from recipeyak.turnstile import verify_token


def _verify(
    body: dict[str, Any], *, remote_ip: str | None = "1.2.3.4"
) -> tuple[bool, dict[str, str]]:
    """Returns the result and the form data sent to siteverify."""
    res = httpx.Response(
        200, json=body, request=httpx.Request("POST", "https://example.com")
    )
    with (
        patch.object(config, "TURNSTILE_SECRET_KEY", "secret"),
        patch("recipeyak.turnstile.httpx.post", return_value=res) as post,
    ):
        ok = verify_token("token", action="signup", remote_ip=remote_ip)
    return ok, post.call_args.kwargs["data"]


def test_accepts_matching_hostname_and_action() -> None:
    ok, data = _verify(
        {"success": True, "hostname": "recipeyak.com", "action": "signup"}
    )
    assert ok
    assert data["remoteip"] == "1.2.3.4"


@pytest.mark.parametrize(
    "body",
    [
        {"success": False, "hostname": "recipeyak.com", "action": "signup"},
        {"success": True, "hostname": "evil.example", "action": "signup"},
        {"success": True, "hostname": "recipeyak.com", "action": "login"},
        {"success": True, "hostname": "recipeyak.com"},
    ],
)
def test_rejects(body: dict[str, Any]) -> None:
    ok, _ = _verify(body)
    assert not ok


def test_accepts_testing_key() -> None:
    ok, _ = _verify(
        {
            "success": True,
            "hostname": "example.com",
            "metadata": {"result_with_testing_key": True},
        }
    )
    assert ok


def test_omits_missing_remote_ip() -> None:
    _, data = _verify({"success": False}, remote_ip=None)
    assert "remoteip" not in data
