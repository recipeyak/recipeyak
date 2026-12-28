//! Recipe durations: ISO 8601, like `PT1H30M`, or text like "1 1/2 hours".

use jiff::{Span, SpanRelativeTo, Unit};

use crate::ingredients::quantity::{fraction_to_decimal, max_quantity, unicode_fractions_to_ascii};

/// `None` when it's zero or isn't a duration. Rounds up.
pub fn parse_minutes(text: &str) -> Option<u64> {
    let text = text.trim().to_lowercase();
    let minutes = text
        .parse()
        .ok()
        .or_else(|| span_minutes(&text))
        .or_else(|| amount_minutes(&text))?;
    // Rounded first so 1/60ths don't add up to slightly more than a minute.
    let minutes = ((minutes * 1000.0).round() / 1000.0).ceil();
    (minutes.is_finite() && minutes >= 1.0).then_some(minutes as u64)
}

/// ISO 8601, or text like "1 hour 15 minutes". `None` for years and months,
/// which don't have a fixed length.
fn span_minutes(text: &str) -> Option<f64> {
    let span: Span = text.parse().ok()?;
    span.total((Unit::Minute, SpanRelativeTo::days_are_24_hours()))
        .ok()
}

/// What `Span` doesn't support: fractions, like "1 1/2 hours", ranges, like
/// "12-15 minutes", which use the longest time, and wording like "about 40
/// min." or "1 hour and 15 minutes".
fn amount_minutes(text: &str) -> Option<f64> {
    let text = unicode_fractions_to_ascii(text)
        .replace('–', "-")
        .replace(" and ", " ")
        .replace(". ", " ");
    let text = text[text.find(|c: char| c.is_ascii_digit())?..].trim_end_matches('.');
    let longest = max_quantity(text).trim();
    if let Some(minutes) = span_minutes(longest) {
        return Some(minutes);
    }
    let (amount, unit) = longest.split_at(longest.find(char::is_alphabetic)?);
    if !unit.chars().all(char::is_alphabetic) {
        return None;
    }
    let mut amount = fraction_to_decimal(amount)?;
    // "1-1/2 hours" is one and a half, not a range
    if let Some(whole) = text
        .strip_suffix(longest)
        .and_then(|start| start.strip_suffix('-')?.parse::<u32>().ok())
        && amount < 1.0
    {
        amount += f64::from(whole);
    }
    Some(amount * span_minutes(&format!("1 {unit}"))?)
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
            ("P1W2D", Some(9 * 24 * 60)),
            ("pt45m", Some(45)),
            ("PT1.5H", Some(90)),
            ("P1Y", None),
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
            ("12–15 minutes", Some(15)),
            ("40 Minutes", Some(40)),
            ("40 min.", Some(40)),
            ("1 hr. 15 min.", Some(75)),
            ("about 40 minutes", Some(40)),
            ("About ½ hour", Some(30)),
            ("about 12-15 minutes", Some(15)),
            ("1 hour and 15 minutes", Some(75)),
            ("1 and 1/2 hours", Some(90)),
            ("1 hour, 15 minutes", Some(75)),
            ("1-1/2 hours", Some(90)),
            ("1/4-1/2 hour", Some(30)),
            ("1 1/2 - 2 hours", Some(120)),
            ("45 minutes to 1 hour", Some(60)),
            ("1 1/2 days", Some(36 * 60)),
            ("1/0 hours", None),
            ("1 1/2 hours 15 minutes", None),
            ("1 month", None),
            ("2 small batches", None),
            ("Serves 4 hungry people", None),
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
