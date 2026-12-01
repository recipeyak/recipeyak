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

/// `_ical_fold`: lines of 75 characters or more are wrapped with
/// `textwrap.wrap` and continued with a leading space. Like Python, this
/// counts characters, where RFC 5545 counts octets.
fn fold(line: &str) -> String {
    if line.chars().count() < MAX_LINE {
        return line.to_owned();
    }
    wrap(line, MAX_LINE).join("\r\n ")
}

/// `textwrap.wrap` with `expand_tabs`, `replace_whitespace`,
/// `drop_whitespace` and `break_on_hyphens` off: chunks of words and
/// whitespace fill each line, and a chunk longer than a line is broken.
fn wrap(text: &str, width: usize) -> Vec<String> {
    // TextWrapper._split: runs of whitespace and of everything else
    let is_space = |c: char| matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ');
    let mut chunks: Vec<Vec<char>> = Vec::new();
    for c in text.chars() {
        match chunks.last_mut() {
            Some(chunk) if is_space(chunk[0]) == is_space(c) => chunk.push(c),
            _ => chunks.push(vec![c]),
        }
    }
    // TextWrapper._wrap_chunks, popping from the end like Python's
    chunks.reverse();
    let mut lines = Vec::new();
    while !chunks.is_empty() {
        let mut line: Vec<char> = Vec::new();
        while let Some(chunk) = chunks.last() {
            if line.len() + chunk.len() > width {
                break;
            }
            line.extend(chunks.pop().unwrap());
        }
        // _handle_long_word
        if let Some(chunk) = chunks.last_mut()
            && chunk.len() > width
        {
            let space_left = width - line.len();
            if space_left > 0 {
                let rest = chunk.split_off(space_left);
                line.append(chunk);
                *chunk = rest;
            } else if line.is_empty() {
                line.extend(chunks.pop().unwrap());
            }
        }
        if !line.is_empty() {
            lines.push(line.into_iter().collect());
        }
    }
    lines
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

    /// Values from Python's `_ical_fold`, from `textwrap.wrap`.
    #[test]
    fn fold_matches_python() {
        for (line, expected) in include!("ical_fold_cases.rs") {
            assert_eq!(fold(line), expected, "{line:?}");
        }
    }

    #[test]
    fn escape_matches_python() {
        assert_eq!(
            escape("a\\Nb, c; d\\e\r\nf\ng"),
            "a\\nb\\, c\\; d\\\\e\\nf\\ng"
        );
    }
}
