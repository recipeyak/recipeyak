//! iCalendar output, ported from `recipeyak/ical.py`.

use std::fmt::{self, Arguments, Display, Formatter, Write};

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};

const MAX_LINE_LEN: usize = 75;
const EVENT_SIZE_HINT: usize = 400;

pub struct Event<'a> {
    pub id: Arguments<'a>,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub summary: &'a str,
    pub description: Arguments<'a>,
    pub url: Arguments<'a>,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
}

pub struct Calendar {
    output: String,
    line: String,
}

impl Calendar {
    pub fn new(id: &str, name: &str, description: Arguments, event_count: usize) -> Self {
        let mut calendar = Self {
            output: String::with_capacity(EVENT_SIZE_HINT * (event_count + 1)),
            line: String::with_capacity(2 * MAX_LINE_LEN),
        };
        calendar.line(format_args!("BEGIN:VCALENDAR"));
        calendar.text("PRODID", format_args!("{id}"));
        calendar.line(format_args!("CALSCALE:GREGORIAN"));
        calendar.line(format_args!("VERSION:2.0"));
        calendar.text("X-WR-CALNAME", format_args!("{name}"));
        calendar.text("X-WR-CALDESC", description);
        calendar
    }

    /// Each event is `TRANSPARENT`, as Django's only caller makes them.
    pub fn push(&mut self, event: &Event) {
        self.line(format_args!("BEGIN:VEVENT"));
        self.line(format_args!("CREATED:{}", UtcDateTime(event.created)));
        self.text("DESCRIPTION", event.description);
        self.line(format_args!("DTEND;VALUE=DATE:{}", Date(event.end)));
        self.line(format_args!("DTSTAMP:{}", UtcDateTime(event.modified)));
        self.line(format_args!("DTSTART;VALUE=DATE:{}", Date(event.start)));
        self.line(format_args!(
            "LAST-MODIFIED:{}",
            UtcDateTime(event.modified)
        ));
        self.text("SUMMARY", format_args!("{}", event.summary));
        self.line(format_args!("TRANSP:TRANSPARENT"));
        self.text("UID", event.id);
        self.line(format_args!("URL:{}", event.url));
        self.line(format_args!("END:VEVENT"));
    }

    pub fn finish(mut self) -> String {
        self.line(format_args!("END:VCALENDAR"));
        self.output
    }

    fn text(&mut self, key: &str, value: Arguments) {
        self.line.clear();
        self.line.push_str(key);
        self.line.push(':');
        Escaped(&mut self.line)
            .write_fmt(value)
            .expect("writing to a string cannot fail");
        self.fold_line();
    }

    fn line(&mut self, line: Arguments) {
        self.line.clear();
        self.line
            .write_fmt(line)
            .expect("writing to a string cannot fail");
        self.fold_line();
    }

    fn fold_line(&mut self) {
        let mut rest = self.line.as_str();
        let mut limit = MAX_LINE_LEN;
        while rest.len() > MAX_LINE_LEN {
            let mut end = rest.floor_char_boundary(limit);
            if rest[end..].starts_with(char::is_whitespace) {
                end = rest.floor_char_boundary(end - 1);
            }
            let (folded, remaining) = rest.split_at(end);
            self.output.push_str(folded);
            self.output.push_str("\r\n ");
            rest = remaining;
            limit = MAX_LINE_LEN - 1;
        }
        self.output.push_str(rest);
        self.output.push_str("\r\n");
    }
}

struct Escaped<'a>(&'a mut String);

impl Write for Escaped<'_> {
    fn write_str(&mut self, mut text: &str) -> fmt::Result {
        while let Some(index) = text.find(['\\', ',', ';', '\n']) {
            self.0.push_str(&text[..index]);
            self.0.push_str(match text.as_bytes()[index] {
                b'\n' => r"\n",
                b',' => r"\,",
                b';' => r"\;",
                _ => r"\\",
            });
            text = &text[index + 1..];
        }
        self.0.push_str(text);
        Ok(())
    }
}

struct Date(NaiveDate);

impl Display for Date {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(
            f,
            "{:04}{:02}{:02}",
            self.0.year(),
            self.0.month(),
            self.0.day()
        )
    }
}

struct UtcDateTime(DateTime<Utc>);

impl Display for UtcDateTime {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(
            f,
            "{}T{:02}{:02}{:02}Z",
            Date(self.0.date_naive()),
            self.0.hour(),
            self.0.minute(),
            self.0.second()
        )
    }
}

#[cfg(test)]
mod tests {
    use chrono::Days;
    use icalendar::{Component, EventLike};

    use super::*;

    fn ours(summary: &str, description: &str, url: &str) -> String {
        let start = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let created = "2026-01-02T03:04:05.678Z".parse().unwrap();
        let mut calendar = Calendar::new("-//A//B//EN", "Name", format_args!("{description}"), 1);
        calendar.push(&Event {
            id: format_args!("core_scheduledrecipe:{}", 7),
            start,
            end: start + Days::new(1),
            summary,
            description: format_args!("{description}"),
            url: format_args!("{url}"),
            created,
            modified: created,
        });
        calendar.finish()
    }

    fn icalendar_crate(summary: &str, description: &str, url: &str) -> String {
        let start = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        let created: DateTime<Utc> = "2026-01-02T03:04:05.678Z".parse().unwrap();
        let mut calendar = icalendar::Calendar::empty();
        calendar
            .append_property(("PRODID", "-//A//B//EN"))
            .append_property(("CALSCALE", "GREGORIAN"))
            .append_property(("VERSION", "2.0"))
            .append_property(("X-WR-CALNAME", "Name"))
            .append_property(("X-WR-CALDESC", description));
        calendar.push(
            icalendar::Event::new()
                .uid("core_scheduledrecipe:7")
                .starts(start)
                .ends(start + Days::new(1))
                .summary(summary)
                .description(description)
                .url(url)
                .add_property("TRANSP", "TRANSPARENT")
                .created(created)
                .timestamp(created)
                .last_modified(created)
                .done(),
        );
        calendar.done().to_string()
    }

    #[test]
    fn matches_the_icalendar_crate() {
        for summary in ["", "Soup", r"a\b, c; d", "two\nlines", "Crème Brûlée"] {
            assert_eq!(
                ours(summary, summary, "https://example.com"),
                icalendar_crate(summary, summary, "https://example.com"),
                "{summary}"
            );
        }
        for len in 0..320 {
            let words: String = "some, words; of text ".chars().cycle().take(len).collect();
            let url = "x".repeat(len);
            assert_eq!(
                ours(&words, &words, &url),
                icalendar_crate(&words, &words, &url),
                "{len}"
            );
        }
    }

    #[test]
    fn folds_multibyte_text_without_losing_any() {
        for len in 0..200 {
            let summary: String = "crème 🍲\u{3000}漢字 ".chars().cycle().take(len).collect();
            let output = ours(&summary, "", "");
            assert!(
                output
                    .split("\r\n")
                    .all(|line| line.len() <= MAX_LINE_LEN + 1)
            );
            assert!(
                output
                    .replace("\r\n ", "")
                    .contains(&format!("\r\nSUMMARY:{summary}\r\n")),
                "{len}"
            );
        }
    }
}
