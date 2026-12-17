import socket
from typing import Any, ClassVar, Self

import pytest
import requests
from advocate.exceptions import UnacceptableAddressException
from curl_cffi import requests as curl_requests
from yarl import URL

from recipeyak.scraper import fetch


def _fake_getaddrinfo(ip: str) -> Any:
    def getaddrinfo(host: str, port: int, *args: object) -> list[Any]:
        family = socket.AF_INET6 if ":" in ip else socket.AF_INET
        sockaddr = (ip, port, 0, 0) if ":" in ip else (ip, port)
        return [(family, socket.SOCK_STREAM, 6, "", sockaddr)]

    return getaddrinfo


def test_pinned_resolve_pins_public_address(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(socket, "getaddrinfo", _fake_getaddrinfo("93.184.216.34"))
    assert (
        fetch._pinned_resolve(URL("https://example.com/recipe"))
        == "example.com:443:93.184.216.34"
    )


@pytest.mark.parametrize("ip", ["127.0.0.1", "10.0.0.5", "169.254.169.254", "::1"])
def test_pinned_resolve_rejects_internal_addresses(
    monkeypatch: pytest.MonkeyPatch, ip: str
) -> None:
    monkeypatch.setattr(socket, "getaddrinfo", _fake_getaddrinfo(ip))
    with pytest.raises(UnacceptableAddressException):
        fetch._pinned_resolve(URL("https://example.com/recipe"))


def test_impersonated_fetch_rejects_redirect_to_internal_address(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    addresses = {"example.com": "93.184.216.34", "internal.example.com": "10.0.0.5"}

    def getaddrinfo(host: str, port: int, *args: object) -> Any:
        return _fake_getaddrinfo(addresses[host])(host, port)

    class RedirectResponse:
        status_code = 302
        headers: ClassVar = {"location": "http://internal.example.com/secret"}

        def close(self) -> None:
            pass

    class FakeSession:
        def __init__(self, **kwargs: object) -> None:
            self.cookies = kwargs["cookies"]

        def __enter__(self) -> Self:
            return self

        def __exit__(self, *args: object) -> None:
            pass

        def get(self, url: str, **kwargs: object) -> RedirectResponse:
            assert url == "https://example.com/recipe"
            return RedirectResponse()

    monkeypatch.setattr(socket, "getaddrinfo", getaddrinfo)
    monkeypatch.setattr(curl_requests, "Session", FakeSession)

    with pytest.raises(UnacceptableAddressException):
        fetch._fetch_bytes_impersonated(url="https://example.com/recipe")


def _http_error(status: int) -> requests.exceptions.HTTPError:
    response = requests.Response()
    response.status_code = status
    return requests.exceptions.HTTPError(response=response)


def test_fetch_bytes_falls_back_on_403(monkeypatch: pytest.MonkeyPatch) -> None:
    def blocked(*, url: str) -> tuple[bytes, str]:
        raise _http_error(403)

    monkeypatch.setattr(fetch, "_fetch_bytes", blocked)
    monkeypatch.setattr(
        fetch, "_fetch_bytes_impersonated", lambda *, url: (b"<html>", "text/html")
    )

    assert fetch.fetch_bytes(url="https://example.com") == (b"<html>", "text/html")


def test_fetch_bytes_raises_original_error_when_fallback_fails(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def blocked(*, url: str) -> tuple[bytes, str]:
        raise _http_error(403)

    def also_blocked(*, url: str) -> tuple[bytes, str]:
        raise curl_requests.exceptions.HTTPError("403")

    monkeypatch.setattr(fetch, "_fetch_bytes", blocked)
    monkeypatch.setattr(fetch, "_fetch_bytes_impersonated", also_blocked)

    with pytest.raises(requests.exceptions.HTTPError) as exc_info:
        fetch.fetch_bytes(url="https://example.com")
    assert exc_info.value.response is not None
    assert exc_info.value.response.status_code == 403


def test_fetch_bytes_does_not_fall_back_on_404(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def not_found(*, url: str) -> tuple[bytes, str]:
        raise _http_error(404)

    def unexpected(*, url: str) -> tuple[bytes, str]:
        raise AssertionError("should not fall back")

    monkeypatch.setattr(fetch, "_fetch_bytes", not_found)
    monkeypatch.setattr(fetch, "_fetch_bytes_impersonated", unexpected)

    with pytest.raises(requests.exceptions.HTTPError):
        fetch.fetch_bytes(url="https://example.com")
