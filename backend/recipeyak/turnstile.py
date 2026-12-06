import httpx

from recipeyak import config

HOSTNAME = "recipeyak.com"


def verify_token(token: str, *, action: str, remote_ip: str | None) -> bool:
    if not config.TURNSTILE_SECRET_KEY:
        raise ValueError("TURNSTILE_SECRET_KEY is not configured")
    data = {"secret": config.TURNSTILE_SECRET_KEY, "response": token}
    if remote_ip:
        data["remoteip"] = remote_ip
    res = httpx.post(
        "https://challenges.cloudflare.com/turnstile/v0/siteverify",
        data=data,
        timeout=10,
    )
    res.raise_for_status()
    body = res.json()
    if body["success"] is not True:
        return False
    # Cloudflare's dev test keys always report hostname example.com and no
    # action. Only test secrets return this, so production can't hit it.
    if body.get("metadata", {}).get("result_with_testing_key") is True:
        return True
    # Reject tokens solved on another site or for a different widget.
    return bool(body.get("hostname") == HOSTNAME and body.get("action") == action)
