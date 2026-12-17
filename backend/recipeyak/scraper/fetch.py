import socket
import time
from collections.abc import Iterable, Mapping
from io import BytesIO

import requests
from advocate.addrvalidator import AddrValidator
from advocate.exceptions import UnacceptableAddressException
from curl_cffi import CurlOpt
from curl_cffi import requests as curl_requests
from urllib3.util.retry import Retry
from yarl import URL

from recipeyak.scraper.safe_session import SafeSession

MAX_RES_LENGTH = 40 * 1024 * 1024  # 40MB
TIMEOUT = 5
MAX_REDIRECTS = 5

_addr_validator = AddrValidator()


def fetch_bytes(*, url: str) -> tuple[bytes, str]:
    try:
        return _fetch_bytes(url=url)
    except requests.exceptions.HTTPError as e:
        if e.response is None or e.response.status_code not in (401, 403):
            raise
        # Some sites (e.g. NYT Cooking) block on TLS fingerprint, so retry
        # looking like Chrome.
        try:
            return _fetch_bytes_impersonated(url=url)
        except curl_requests.exceptions.RequestException:
            raise e from None


def _fetch_bytes(*, url: str) -> tuple[bytes, str]:
    start = time.monotonic()
    with SafeSession(
        max_retries=Retry(
            total=3, backoff_factor=0.3, status_forcelist=(429, 500, 502, 503, 504)
        )
    ) as http:
        response = http.get(
            url,
            timeout=TIMEOUT,
            allow_redirects=True,
            stream=True,
            headers={
                # naive attempt to look like a browser
                "Host": URL(url).host,
                "User-Agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.5 Safari/605.1.15",
                "Accept-Language": "en-US,en;q=0.9",
                "Connection": "keep-alive",
            },
        )
    response.raise_for_status()
    body = _read_limited(
        response.headers, response.iter_content(16 * 1024), start=start
    )
    return body, response.headers["content-type"]


def _pinned_resolve(url: URL) -> str:
    """
    Resolve the host ourselves, check the address the same way advocate does,
    and return a CURLOPT_RESOLVE entry so curl connects to that address and
    can't be pointed elsewhere by a second DNS lookup.
    """
    host = url.raw_host
    port = url.port
    if url.scheme not in {"http", "https"} or not host or port is None:
        raise UnacceptableAddressException(str(url))
    if not _addr_validator.is_hostname_allowed(host):
        raise UnacceptableAddressException(host)
    try:
        addrinfo = socket.getaddrinfo(host, port, 0, socket.SOCK_STREAM)
    except socket.gaierror as e:
        raise curl_requests.exceptions.DNSError(str(e)) from e
    for info in addrinfo:
        if _addr_validator.is_addrinfo_allowed(info):
            ip = str(info[4][0])
            return f"{host}:{port}:{f'[{ip}]' if ':' in ip else ip}"
    raise UnacceptableAddressException(host)


def _fetch_bytes_impersonated(*, url: str) -> tuple[bytes, str]:
    start = time.monotonic()
    current = URL(url)
    cookies = curl_requests.Cookies()
    # follow redirects ourselves so each hop's address gets checked
    for _ in range(MAX_REDIRECTS + 1):
        # curl_options are per session, so each hop gets its own session
        # pinned to the address we checked
        with curl_requests.Session(
            impersonate="chrome",
            trust_env=False,
            cookies=cookies,
            curl_options={
                CurlOpt.RESOLVE: [_pinned_resolve(current)],
                CurlOpt.PROTOCOLS_STR: "http,https",
            },
        ) as http:
            response = http.get(
                str(current), timeout=TIMEOUT, allow_redirects=False, stream=True
            )
            cookies = http.cookies
            try:
                location = response.headers.get("location")
                if response.status_code in {301, 302, 303, 307, 308} and location:
                    current = current.join(URL(location))
                    continue
                response.raise_for_status()
                body = _read_limited(
                    response.headers, response.iter_content(16 * 1024), start=start
                )
                return body, response.headers["content-type"]
            finally:
                response.close()
    raise curl_requests.exceptions.TooManyRedirects(url)


def _read_limited(
    headers: Mapping[str, str | None], chunks: Iterable[bytes], *, start: float
) -> bytes:
    # via https://stackoverflow.com/a/22347526
    # and https://github.com/getsentry/sentry/blob/66b93770e95290a3ab257311e4a2598304fb4e6f/src/sentry/http.py#L171
    try:
        content_len = int(headers["content-length"] or "")
    except LookupError, ValueError:
        content_len = 0
    if content_len > MAX_RES_LENGTH:
        raise OverflowError
    buf = BytesIO()
    size = 0
    for chunk in chunks:
        if time.monotonic() - start > TIMEOUT:
            raise TimeoutError
        buf.write(chunk)
        size += len(chunk)
        if size > MAX_RES_LENGTH:
            raise OverflowError
    return buf.getvalue()


def fetch_content_length(*, url: str) -> int | None:
    """
    grab the content-length of the response without downloading the entire file
    """
    with SafeSession(
        max_retries=Retry(
            total=3, backoff_factor=0.3, status_forcelist=(429, 500, 502, 503, 504)
        )
    ) as http:
        response = http.get(
            url,
            timeout=TIMEOUT,
            allow_redirects=True,
            stream=True,
            headers={
                # naive attempt to look like a browser
                "Host": URL(url).host,
                "User-Agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.5 Safari/605.1.15",
                "Accept-Language": "en-US,en;q=0.9",
                "Connection": "keep-alive",
            },
        )
    response.raise_for_status()

    # via https://stackoverflow.com/a/22347526
    # and https://github.com/getsentry/sentry/blob/66b93770e95290a3ab257311e4a2598304fb4e6f/src/sentry/http.py#L171
    try:
        size = int(response.headers["content-length"])
        if size > MAX_RES_LENGTH:
            raise OverflowError
        return size
    except LookupError, ValueError:
        return None
