use chrono::{DateTime, Local, Utc};

/// Delta in milliseconds between the Unix and Cocoa epochs.
/// Roughly equals 31 years.
const UNIX_COCOA_DELTA_MILLIS: i64 = 978307200000;

/// Trait to parse a Cocoa timestamp into a `NaiveDateTime`.
pub trait ParseCocoaTimestamp {
    fn from_cocoa_timestamp(cocoa_timestamp: f64) -> Result<Self, String>
    where
        Self: Sized;
}

impl ParseCocoaTimestamp for chrono::NaiveDateTime {
    fn from_cocoa_timestamp(timestamp: f64) -> Result<Self, String> {
        let datetime = cocoa_timestamp_to_utc(timestamp)
            .ok_or("Could not convert timestamp to NaiveDateTime")?;

        // Converting via `Local` applies the UTC offset that was in effect at the given point in
        // time (e.g. respecting daylight saving time) rather than the current one.
        Ok(datetime.with_timezone(&Local).naive_local())
    }
}

/// Converts a Cocoa timestamp, i.e. the number of seconds since 2001-01-01 00:00:00 UTC, into a
/// UTC date.
fn cocoa_timestamp_to_utc(timestamp: f64) -> Option<DateTime<Utc>> {
    let timestamp_millis = (timestamp * 1000.0).round() as i64;
    DateTime::from_timestamp_millis(timestamp_millis + UNIX_COCOA_DELTA_MILLIS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn converts_cocoa_epoch() {
        assert_eq!(
            cocoa_timestamp_to_utc(0.0),
            Some(Utc.with_ymd_and_hms(2001, 1, 1, 0, 0, 0).unwrap())
        );
    }

    #[test]
    fn converts_timestamp_without_losing_precision() {
        // 2024-03-01 09:30:15.250 UTC
        let timestamp = 730_978_215.25;

        assert_eq!(
            cocoa_timestamp_to_utc(timestamp),
            Some(
                Utc.with_ymd_and_hms(2024, 3, 1, 9, 30, 15).unwrap()
                    + chrono::TimeDelta::milliseconds(250)
            )
        );
    }

    #[test]
    fn converts_timestamps_before_cocoa_epoch() {
        assert_eq!(
            cocoa_timestamp_to_utc(-86_400.0),
            Some(Utc.with_ymd_and_hms(2000, 12, 31, 0, 0, 0).unwrap())
        );
    }
}
