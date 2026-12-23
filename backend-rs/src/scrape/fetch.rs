//! Fetches pages and images from URLs users give us. It only connects to
//! public addresses, so users can't reach our internal services (SSRF), and
//! limits how much it reads and for how long.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use futures_util::StreamExt;
use tokio::time::{sleep, timeout};
use url::{Host, Position, Url};
use wreq::dns::{Addrs, Name, Resolve, Resolving};
use wreq::{Client, Response, StatusCode, redirect};
use wreq_util::Emulation;

const MAX_BODY: usize = 40 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
const MAX_ATTEMPTS: u32 = 3;

#[derive(Debug)]
pub enum FetchError {
    /// Not http(s), or it isn't on the public internet.
    UnacceptableUrl,
    /// The site is down, too slow, sent too much or responded with an error.
    Failed(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for FetchError {
    fn from(err: E) -> Self {
        FetchError::Failed(err.into())
    }
}

pub struct Body {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

pub struct Fetcher {
    client: Client,
    allow_private: bool,
}

impl Fetcher {
    /// `allow_private` is for tests, whose fake sites are on localhost.
    pub fn new(allow_private: bool) -> anyhow::Result<Self> {
        let client = Client::builder()
            .emulation(Emulation::Chrome149)
            .cookie_store(true)
            .no_proxy()
            // Followed in `send`, which checks each URL.
            .redirect(redirect::Policy::none())
            .dns_resolver(PublicResolver { allow_private })
            .build()?;
        Ok(Self {
            client,
            allow_private,
        })
    }

    pub async fn get(&self, url: &Url, limit: Duration) -> Result<Body, FetchError> {
        timeout(limit, async {
            let response = self.send(url).await?;
            if response
                .content_length()
                .is_some_and(|len| len > MAX_BODY as u64)
            {
                return Err(anyhow::anyhow!("response is too large").into());
            }
            let content_type = header(&response, "content-type")
                .unwrap_or_default()
                .to_owned();
            let mut stream = response.bytes_stream();
            let mut bytes = Vec::new();
            while let Some(chunk) = stream.next().await {
                bytes.extend_from_slice(&chunk?);
                if bytes.len() > MAX_BODY {
                    return Err(anyhow::anyhow!("response is too large").into());
                }
            }
            Ok(Body {
                bytes,
                content_type,
            })
        })
        .await?
    }

    /// The `Content-Length` if it's an image, without downloading the body.
    pub async fn image_size(&self, url: &Url, limit: Duration) -> Option<u64> {
        let response = timeout(limit, self.send(url)).await.ok()?.ok()?;
        if !header(&response, "content-type")?.starts_with("image/") {
            return None;
        }
        header(&response, "content-length")?.parse().ok()
    }

    /// GET the URL, following redirects and retrying temporary failures.
    async fn send(&self, url: &Url) -> Result<Response, FetchError> {
        let mut url = url.clone();
        for _ in 0..=MAX_REDIRECTS {
            self.check(&url)?;
            let response = self.send_with_retries(&url).await?;
            let location = header(&response, "location");
            match location {
                Some(location) if response.status().is_redirection() => {
                    url = url.join(location)?;
                }
                _ => return Ok(response.error_for_status()?),
            }
        }
        Err(anyhow::anyhow!("too many redirects").into())
    }

    async fn send_with_retries(&self, url: &Url) -> Result<Response, FetchError> {
        let target = &url[..Position::AfterQuery];
        let mut attempt = 1;
        loop {
            let result = self.client.get(target).send().await;
            let retry = match &result {
                Ok(response) => {
                    let status = response.status();
                    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
                }
                Err(err) => !is_unacceptable(err),
            };
            if !retry || attempt == MAX_ATTEMPTS {
                return result.map_err(|err| {
                    if is_unacceptable(&err) {
                        FetchError::UnacceptableUrl
                    } else {
                        err.into()
                    }
                });
            }
            sleep(Duration::from_millis(300) * attempt).await;
            attempt += 1;
        }
    }

    /// Checks what the resolver doesn't see: the scheme, the port, and hosts
    /// that are already IP addresses.
    fn check(&self, url: &Url) -> Result<(), FetchError> {
        let port = match url.scheme() {
            "http" | "https" => url.port(),
            _ => return Err(FetchError::UnacceptableUrl),
        };
        let ip: Option<IpAddr> = match url.host() {
            Some(Host::Ipv4(ip)) => Some(ip.into()),
            Some(Host::Ipv6(ip)) => Some(ip.into()),
            Some(Host::Domain(_)) => None,
            None => return Err(FetchError::UnacceptableUrl),
        };
        let allowed = self.allow_private
            || (matches!(port, None | Some(80 | 443)) && ip.is_none_or(is_public));
        if allowed {
            Ok(())
        } else {
            Err(FetchError::UnacceptableUrl)
        }
    }
}

fn header<'a>(response: &'a Response, name: &str) -> Option<&'a str> {
    response.headers().get(name)?.to_str().ok()
}

/// Leaves out private addresses. The client connects to exactly what this
/// returns, so a second DNS lookup can't point it elsewhere.
struct PublicResolver {
    allow_private: bool,
}

#[derive(Debug)]
struct NoPublicAddress;

impl std::fmt::Display for NoPublicAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("host has no public address")
    }
}

impl std::error::Error for NoPublicAddress {}

fn is_unacceptable(err: &wreq::Error) -> bool {
    let mut source = std::error::Error::source(err);
    while let Some(err) = source {
        if err.is::<NoPublicAddress>() {
            return true;
        }
        source = err.source();
    }
    false
}

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let allow_private = self.allow_private;
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|addr| allow_private || is_public(addr.ip()))
                .collect();
            if addrs.is_empty() {
                return Err(NoPublicAddress.into());
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

/// Everything but <https://www.iana.org/assignments/iana-ipv4-special-registry>.
fn is_public_v4(ip: Ipv4Addr) -> bool {
    !matches!(
        ip.octets(),
        [0 | 10 | 127, ..]
            | [100, 64..=127, ..]
            | [169, 254, ..]
            | [172, 16..=31, ..]
            | [192, 0, 0 | 2, _]
            | [192, 88, 99, _]
            | [192, 168, ..]
            | [198, 18 | 19, ..]
            | [198, 51, 100, _]
            | [203, 0, 113, _]
            | [224..=255, ..]
    )
}

/// Global unicast (`2000::/3`), except ranges that are reserved or tunnel to
/// an IPv4 address.
fn is_public_v6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    matches!(segments[0], 0x2000..=0x3ffe)
        && !matches!(segments, [0x2001, 0..=0x1ff | 0xdb8, ..] | [0x2002, ..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses() {
        for ip in ["93.184.216.34", "172.32.0.1", "2606:4700::6810:84e5"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "0.0.0.0",
            "127.0.0.1",
            "10.0.0.5",
            "100.64.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.168.1.1",
            "224.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "fe80::1",
            "fd00:ec2::254",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::",
            "2001:db8::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[tokio::test]
    async fn rejects_internal_urls() {
        let fetcher = Fetcher::new(false).unwrap();
        for url in [
            "http://127.0.0.1/",
            "http://0x7f.1/",
            "http://[::1]/",
            // only known to be internal once it's resolved
            "http://localhost/",
            "http://93.184.216.34:5432/",
            "ftp://93.184.216.34/",
            "file:///etc/passwd",
        ] {
            let result = fetcher
                .get(&url.parse().unwrap(), Duration::from_secs(5))
                .await;
            assert!(matches!(result, Err(FetchError::UnacceptableUrl)), "{url}");
        }
    }
}
