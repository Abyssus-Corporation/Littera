//! Turns domain values into text for display.

use chrono::{DateTime, Datelike, Local, NaiveDate};

use crate::{i18n::t, mail::engine::MailError};

/// Time for today, then "Yesterday", weekday within the week, and finally the date.
pub fn received(timestamp: i64) -> String {
    let Some(time) = DateTime::from_timestamp(timestamp, 0).filter(|_| timestamp > 0) else {
        return String::new();
    };
    let time = time.with_timezone(&Local);
    let today = Local::now().date_naive();
    match day_label(time.date_naive(), today) {
        Some(label) => label,
        None => time.format("%-H:%M").to_string(),
    }
}

/// `None` for today.
fn day_label(date: NaiveDate, today: NaiveDate) -> Option<String> {
    let strings = t();
    let month = || strings.months[date.month0() as usize];
    Some(match (today - date).num_days() {
        ..=0 => return None,
        1 => strings.yesterday.to_string(),
        2..=6 => strings.weekdays[date.weekday().num_days_from_monday() as usize].to_string(),
        _ if date.year() == today.year() => (strings.day_month)(date.day(), month()),
        _ => format!("{} {}", (strings.day_month)(date.day(), month()), date.year()),
    })
}

pub fn mail_error(error: &MailError) -> &'static str {
    match error {
        MailError::Connection(_) => t().error_connection,
        MailError::Tls(_) => t().error_tls,
        MailError::Rejected => t().error_rejected,
        MailError::Keychain(_) => t().error_keychain,
        MailError::Protocol(_) => t().error_protocol,
    }
}

/// A file size as people read it.
pub fn size(bytes: usize) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{} KB", bytes.div_ceil(1024)),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_grow_with_age() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = day(2026, 12, 12);
        assert_eq!(day_label(today, today), None);
        assert_eq!(day_label(day(2026, 12, 11), today).unwrap(), "Yesterday");
        assert_eq!(day_label(day(2026, 12, 7), today).unwrap(), "Mon");
        assert_eq!(day_label(day(2026, 11, 2), today).unwrap(), "2 Nov");
        assert_eq!(day_label(day(2025, 11, 2), today).unwrap(), "2 Nov 2025");
    }
}
