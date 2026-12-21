//! iCalendar output, ported from `recipeyak/ical.py`.

use chrono::{DateTime, NaiveDate, Utc};
use icalendar::{Calendar, Component, EventLike};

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

/// `calendar`, with each event `TRANSPARENT`, as Django's only caller makes
/// them.
pub fn calendar(id: &str, name: &str, description: &str, events: &[Event]) -> String {
    let mut calendar = Calendar::empty();
    calendar
        .append_property(("PRODID", id))
        .append_property(("CALSCALE", "GREGORIAN"))
        .append_property(("VERSION", "2.0"))
        .append_property(("X-WR-CALNAME", name))
        .append_property(("X-WR-CALDESC", description));
    for event in events {
        calendar.push(
            icalendar::Event::new()
                .uid(&event.id)
                .starts(event.start)
                .ends(event.end)
                .summary(&event.summary)
                .description(&event.description)
                .url(&event.url)
                .add_property("TRANSP", "TRANSPARENT")
                .created(event.created)
                .timestamp(event.modified)
                .last_modified(event.modified)
                .done(),
        );
    }
    calendar.done().to_string()
}
