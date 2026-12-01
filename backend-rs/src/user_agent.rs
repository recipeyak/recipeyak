//! Port of `recipeyak.user_agent`: a rough device, OS and browser for the
//! sessions list. The first matching entry wins, so the order matters.

use std::sync::LazyLock;

use regex::Regex;

pub struct Device {
    pub kind: Option<&'static str>,
    pub os: Option<&'static str>,
    pub browser: Option<&'static str>,
}

enum Matcher {
    Contains(&'static str),
    Regex(LazyLock<Regex>),
}

impl Matcher {
    fn is_match(&self, user_agent: &str) -> bool {
        match self {
            Matcher::Contains(needle) => user_agent.contains(needle),
            Matcher::Regex(re) => re.is_match(user_agent),
        }
    }
}

macro_rules! re {
    ($pattern:literal) => {
        Matcher::Regex(LazyLock::new(|| Regex::new($pattern).unwrap()))
    };
}

const BROWSERS: [(&str, &str); 5] = [
    ("Chrome", "Chrome"),
    ("Safari", "Safari"),
    ("Firefox", "Firefox"),
    ("Opera", "Opera"),
    ("IE", "Internet Explorer"),
];

const MOBILE_DEVICES: [(&str, &str); 3] = [
    ("Android", "Android"),
    ("iPhone", "iPhone"),
    ("iPad", "iPad"),
];

static DESKTOP_DEVICES: [(Matcher, &str); 15] = [
    (Matcher::Contains("Linux"), "Linux"),
    (re!("Mac OS X 10[._]9"), "OS X Mavericks"),
    (re!("Mac OS X 10[._]10"), "OS X Yosemite"),
    (re!("Mac OS X 10[._]11"), "OS X El Capitan"),
    (re!("Mac OS X 10[._]12"), "macOS Sierra"),
    (re!("Mac OS X 10[._]13"), "macOS High Sierra"),
    (re!("Mac OS X 10[._]14"), "macOS Mojave"),
    (Matcher::Contains("Mac OS X"), "OS X"),
    (Matcher::Contains("NT 5.1"), "Windows XP"),
    (Matcher::Contains("NT 6.0"), "Windows Vista"),
    (Matcher::Contains("NT 6.1"), "Windows 7"),
    (Matcher::Contains("NT 6.2"), "Windows 8"),
    (Matcher::Contains("NT 6.3"), "Windows 8.1"),
    (Matcher::Contains("NT 10.0"), "Windows 10"),
    (Matcher::Contains("Windows"), "Windows"),
];

pub fn parse(user_agent: &str) -> Device {
    let mobile = MOBILE_DEVICES
        .iter()
        .find(|(needle, _)| user_agent.contains(needle));
    let desktop = DESKTOP_DEVICES
        .iter()
        .find(|(matcher, _)| matcher.is_match(user_agent));
    Device {
        kind: match (mobile, desktop) {
            (Some(_), _) => Some("mobile"),
            (None, Some(_)) => Some("desktop"),
            (None, None) => None,
        },
        os: mobile.map(|(_, os)| *os).or(desktop.map(|(_, os)| *os)),
        browser: BROWSERS
            .iter()
            .find(|(needle, _)| user_agent.contains(needle))
            .map(|(_, browser)| *browser),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `user_agent_test.py`'s cases.
    #[test]
    fn matches_django() {
        let cases = [
            (
                "Mozilla/4.0 (Windows; MSIE 6.0; Windows NT 5.1; SV1; .NET CLR 2.0.50727)",
                Some("desktop"),
                Some("Windows XP"),
                Some("Internet Explorer"),
            ),
            (
                "Mozilla/4.0 (compatible; MSIE 8.0; Windows NT 6.0; Trident/4.0; SLCC1; .NET CLR 2.0.50727; .NET CLR 1.1.4322; InfoPath.2; .NET CLR 3.5.21022; .NET CLR 3.5.30729; MS-RTC LM 8; OfficeLiveConnector.1.4; OfficeLivePatch.1.3; .NET CLR 3.0.30729)",
                Some("desktop"),
                Some("Windows Vista"),
                Some("Internet Explorer"),
            ),
            (
                "Mozilla/5.0 (compatible; MSIE 10.0; Windows NT 6.1; Trident/6.0)",
                Some("desktop"),
                Some("Windows 7"),
                Some("Internet Explorer"),
            ),
            (
                "Mozilla/5.0 (compatible; MSIE 10.0; Windows NT 6.2; Win64; x64; Trident/6.0)",
                Some("desktop"),
                Some("Windows 8"),
                Some("Internet Explorer"),
            ),
            (
                "Mozilla/5.0 (IE 11.0; Windows NT 6.3; Trident/7.0; .NET4.0E; .NET4.0C; rv:11.0) like Gecko",
                Some("desktop"),
                Some("Windows 8.1"),
                Some("Internet Explorer"),
            ),
            (
                "Mozilla/5.0 (iPad; U; CPU OS 4_2_1 like Mac OS X; ja-jp) AppleWebKit/533.17.9 (KHTML, like Gecko) Version/5.0.2 Mobile/8C148 Safari/6533.18.5",
                Some("mobile"),
                Some("iPad"),
                Some("Safari"),
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 7_0 like Mac OS X) AppleWebKit/537.51.1 (KHTML, like Gecko) Version/7.0 Mobile/11A465 Safari/9537.53",
                Some("mobile"),
                Some("iPhone"),
                Some("Safari"),
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_8_2) AppleWebKit/536.26.17 (KHTML, like Gecko) Version/6.0.2 Safari/536.26.17",
                Some("desktop"),
                Some("OS X"),
                Some("Safari"),
            ),
            (
                "Mozilla/5.0 (Linux; U; Android 1.5; de-de; HTC Magic Build/CRB17) AppleWebKit/528.5+ (KHTML, like Gecko) Version/3.1.2 Mobile Safari/525.20.1",
                Some("mobile"),
                Some("Android"),
                Some("Safari"),
            ),
            (
                "Mozilla/5.0 (Windows NT 6.1; Win64; x64; rv:22.0) Gecko/20130328 Firefox/22.0",
                Some("desktop"),
                Some("Windows 7"),
                Some("Firefox"),
            ),
            (
                "Mozilla/5.0 (Windows NT 6.3; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/30.0.1599.101 Safari/537.36",
                Some("desktop"),
                Some("Windows 8.1"),
                Some("Chrome"),
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_14_4) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/74.0.3729.157 Safari/537.36",
                Some("desktop"),
                Some("macOS Mojave"),
                Some("Chrome"),
            ),
            ("Not a legit OS Firefox/51.0", None, None, Some("Firefox")),
            ("Not a legit OS Chrome/54.0.32", None, None, Some("Chrome")),
            ("Not a legit OS Safari/5.2", None, None, Some("Safari")),
            (
                "Linux not a real browser/10.3",
                Some("desktop"),
                Some("Linux"),
                None,
            ),
            (
                "iPad not a real browser/10.3",
                Some("mobile"),
                Some("iPad"),
                None,
            ),
            (
                "iPhone not a real browser/10.3",
                Some("mobile"),
                Some("iPhone"),
                None,
            ),
            (
                "NT 5.1 not a real browser/10.3",
                Some("desktop"),
                Some("Windows XP"),
                None,
            ),
            (
                "NT 6.0 not a real browser/10.3",
                Some("desktop"),
                Some("Windows Vista"),
                None,
            ),
            (
                "NT 6.1 not a real browser/10.3",
                Some("desktop"),
                Some("Windows 7"),
                None,
            ),
            (
                "NT 6.2 not a real browser/10.3",
                Some("desktop"),
                Some("Windows 8"),
                None,
            ),
            (
                "NT 6.3 not a real browser/10.3",
                Some("desktop"),
                Some("Windows 8.1"),
                None,
            ),
            ("Windows", Some("desktop"), Some("Windows"), None),
        ];
        for (agent, kind, os, browser) in cases {
            let device = parse(agent);
            assert_eq!(
                (device.kind, device.os, device.browser),
                (kind, os, browser),
                "{agent}"
            );
        }
    }
}
