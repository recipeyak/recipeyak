//! Recipe durations: ISO 8601, like `PT1H30M`, or text like "1 1/2 hours".

use std::sync::LazyLock;

use regex::Regex;

use crate::ingredients::quantity::unicode_fractions_to_ascii;

/// `None` when it's zero or isn't a duration. Rounds up.
pub fn parse_minutes(text: &str) -> Option<u64> {
    static ISO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?ix)^P (?:([\d.]+)Y)? (?:([\d.]+)M)? (?:([\d.]+)W)? (?:([\d.]+)D)?
              (?:T (?:([\d.]+)H)? (?:([\d.]+)M)? (?:([\d.]+)S)?)?$",
        )
        .unwrap()
    });
    static PART: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(\d+\s+\d+/\d+|\d+/\d+|\d+(?:\.\d+)?)\s*(d|h|m|s)[a-z]*").unwrap()
    });
    const DAY: f64 = 24.0 * 60.0;

    let text = text.trim();
    let minutes = if let Ok(minutes) = text.parse::<f64>() {
        minutes
    } else if let Some(parts) = ISO.captures(text) {
        // years, months, weeks, days, hours, minutes, seconds
        [
            365.0 * DAY,
            30.0 * DAY,
            7.0 * DAY,
            DAY,
            60.0,
            1.0,
            1.0 / 60.0,
        ]
        .iter()
        .zip(parts.iter().skip(1))
        .filter_map(|(size, part)| Some(size * part?.as_str().parse::<f64>().ok()?))
        .sum()
    } else {
        // the longest of a range, like "12-15 minutes" or "12 to 15 minutes"
        let text = unicode_fractions_to_ascii(text);
        let text = text.split_once('-').map_or(text.as_str(), |(_, max)| max);
        let text = text.split_once(" to ").map_or(text, |(_, max)| max);
        PART.captures_iter(text)
            .filter_map(|part| {
                let size = match part[2].to_ascii_lowercase().as_str() {
                    "d" => DAY,
                    "h" => 60.0,
                    "m" => 1.0,
                    _ => 1.0 / 60.0,
                };
                Some(size * number(&part[1])?)
            })
            .sum()
    };
    // Rounded first so 1/60ths don't add up to slightly more than a minute.
    let minutes = ((minutes * 1000.0).round() / 1000.0).ceil();
    (minutes.is_finite() && minutes >= 1.0).then_some(minutes as u64)
}

/// `2`, `1.5`, `1/2` or `1 1/2`.
fn number(text: &str) -> Option<f64> {
    text.split_whitespace()
        .map(|part| match part.split_once('/') {
            Some((top, bottom)) => Some(top.parse::<f64>().ok()? / bottom.parse::<f64>().ok()?),
            None => part.parse().ok(),
        })
        .sum()
}

/// `human_time_duration`: 65 is "1 hour, 5 mins".
pub fn format_minutes(mut minutes: u64) -> String {
    let mut parts = Vec::new();
    for (unit, size) in [
        ("week", 7 * 24 * 60),
        ("day", 24 * 60),
        ("hour", 60),
        ("min", 1),
    ] {
        let amount = minutes / size;
        minutes %= size;
        if amount > 0 {
            let plural = if amount == 1 { "" } else { "s" };
            parts.push(format!("{amount} {unit}{plural}"));
        }
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_durations() {
        for (text, expected) in [
            ("PT1H30M", Some(90)),
            ("PT90M", Some(90)),
            ("P0DT0H35M", Some(35)),
            ("P0Y0M0DT0H35M0.000S", Some(35)),
            ("P1DT2H", Some(26 * 60)),
            ("P2D", Some(2 * 24 * 60)),
            ("PT1200S", Some(20)),
            ("PT61S", Some(2)),
            ("PT0M", None),
            ("45", Some(45)),
            ("1 hour 15 minutes", Some(75)),
            ("1 1/2 hours", Some(90)),
            ("1½ hours", Some(90)),
            ("1.5 hrs", Some(90)),
            ("12-15 minutes", Some(15)),
            ("12 to 15 mins", Some(15)),
            ("overnight", None),
            ("", None),
        ] {
            assert_eq!(parse_minutes(text), expected, "{text}");
        }
    }

    #[test]
    fn formats_durations() {
        assert_eq!(format_minutes(1), "1 min");
        assert_eq!(format_minutes(65), "1 hour, 5 mins");
        assert_eq!(format_minutes(8 * 24 * 60), "1 week, 1 day");
    }
}
