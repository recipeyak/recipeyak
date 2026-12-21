//! iCalendar output, ported from `recipeyak/ical.py`.
//! https://datatracker.ietf.org/doc/html/rfc5545

use chrono::{DateTime, NaiveDate, Utc};

pub struct Event {
    pub id: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub summary: String,
    pub description: String,
    pub url: String,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
}

/// `_ical_escape`: iCalendar TEXT escaping, as the `icalendar` package does.
fn escape(text: &str) -> String {
    text.replace("\\N", "\n")
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

const MAX_LINE: usize = 75;

/// RFC 5545 3.1: lines longer than 75 octets are split, never inside a
/// character, and each continuation starts with a space. Django wraps with
/// `textwrap` instead, which folds elsewhere and counts characters, but
/// both unfold to the same line.
fn fold(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut octets = 0;
    for c in line.chars() {
        if octets + c.len_utf8() > MAX_LINE {
            out.push_str("\r\n ");
            octets = 1;
        }
        octets += c.len_utf8();
        out.push(c);
    }
    out
}

const DATE: &str = "%Y%m%d";
const DATETIME: &str = "%Y%m%dT%H%M%SZ";

/// `calendar`, with each event `TRANSPARENT`, as Django's only caller makes
/// them.
pub fn calendar(id: &str, name: &str, description: &str, events: &[Event]) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\n");
    out += &format!("{}\r\n", fold(&format!("PRODID:{}", escape(id))));
    out += "CALSCALE:GREGORIAN\r\nVERSION:2.0\r\n";
    out += &format!("{}\r\n", fold(&format!("X-WR-CALNAME:{}", escape(name))));
    out += &format!(
        "{}\r\n",
        fold(&format!("X-WR-CALDESC:{}", escape(description)))
    );
    for event in events {
        out += "BEGIN:VEVENT\r\n";
        out += &format!("{}\r\n", fold(&format!("UID:{}", escape(&event.id))));
        out += &format!("DTSTART;VALUE=DATE:{}\r\n", event.start.format(DATE));
        out += &format!("DTEND;VALUE=DATE:{}\r\n", event.end.format(DATE));
        out += &format!(
            "{}\r\n",
            fold(&format!("SUMMARY:{}", escape(&event.summary)))
        );
        out += &format!(
            "{}\r\n",
            fold(&format!("DESCRIPTION:{}", escape(&event.description)))
        );
        out += &format!("{}\r\n", fold(&format!("URL:{}", escape(&event.url))));
        out += "TRANSP:TRANSPARENT\r\n";
        out += &format!("CREATED:{}\r\n", event.created.format(DATETIME));
        let modified = event.modified.format(DATETIME);
        out += &format!("DTSTAMP:{modified}\r\n");
        out += &format!("LAST-MODIFIED:{modified}\r\n");
        out += "END:VEVENT\r\n";
    }
    out += "END:VCALENDAR\r\n";
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_fits_lines_in_75_octets() {
        for line in [
            "SUMMARY:Short".to_owned(),
            format!("SUMMARY:{}", "a".repeat(67)),
            format!("SUMMARY:{}", "a".repeat(68)),
            format!("DESCRIPTION:{}", "word ".repeat(40)),
            format!("SUMMARY:{}", "é".repeat(80)),
            format!("SUMMARY:{}", "🍜".repeat(50)),
            format!("SUMMARY:{}", "ab🍜\t,é ".repeat(30)),
        ] {
            let folded = fold(&line);
            assert!(
                folded.split("\r\n").all(|l| l.len() <= MAX_LINE),
                "{folded:?}"
            );
            assert_eq!(folded.replace("\r\n ", ""), line);
        }
        assert_eq!(fold("SUMMARY:Short"), "SUMMARY:Short");
        assert_eq!(
            fold(&"a".repeat(80)),
            format!("{}\r\n {}", "a".repeat(75), "a".repeat(5))
        );
    }

    #[test]
    fn escape_matches_python() {
        assert_eq!(
            escape("a\\Nb, c; d\\e\r\nf\ng"),
            "a\\nb\\, c\\; d\\\\e\\nf\\ng"
        );
    }
}
