//! Private custody timestamp compatibility. Signed and persisted fields remain strings.

use dasobjectstore_core::utc::timestamp_compat::{
    parse_rfc3339_with_offset, Timestamp, TimestampError,
};

const SECONDS_PER_DAY: i64 = 86_400;
const NANOS_PER_SECOND: u32 = 1_000_000_000;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CustodyTimestamp(Timestamp);

impl CustodyTimestamp {
    pub(crate) fn parse(value: &str) -> Result<(Self, i32), TimestampError> {
        parse_rfc3339_with_offset(value).map(|(timestamp, offset)| (Self(timestamp), offset))
    }

    pub(crate) fn utc_seconds_text(self) -> String {
        let (year, month, day) = self.0.utc_date();
        let time = self.seconds_of_day();
        let hour = time / 3_600;
        let minute = (time % 3_600) / 60;
        let second = (time % 60) + i64::from(self.is_leap_second());
        if (0..=9_999).contains(&year) {
            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
        } else {
            // From a four-digit local year and an offset under 24h, only
            // -0001 and +10000 can be reached. Preserve the catalog's prior
            // normalized diagnostic text even though neither input is canonical.
            format!("{year:+05}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
        }
    }

    pub(crate) fn whole_seconds_since(self, earlier: Self) -> i64 {
        // Preserve the former duration: calendar days plus the UTC time-of-day
        // difference, with an endpoint leap second counted only if crossed.
        let self_time = self.seconds_of_day();
        let earlier_time = earlier.seconds_of_day();
        let leap_adjustment = i128::from(self_time > earlier_time && earlier.is_leap_second())
            - i128::from(self_time < earlier_time && self.is_leap_second());
        let seconds = i128::from(self.0.unix_seconds()) - i128::from(earlier.0.unix_seconds());
        let scale = i128::from(NANOS_PER_SECOND);
        let nanos = (seconds + leap_adjustment) * scale + i128::from(self.0.subsec_nanoseconds())
            - i128::from(earlier.0.subsec_nanoseconds());

        // Signed division truncates toward zero. Parsed years and offsets bound
        // the difference to under 3.2e11 seconds, well within i64.
        (nanos / scale) as i64
    }

    fn seconds_of_day(self) -> i64 {
        self.0.unix_seconds().rem_euclid(SECONDS_PER_DAY)
    }

    fn is_leap_second(self) -> bool {
        self.0.subsec_nanoseconds() >= NANOS_PER_SECOND
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendering_matches_legacy_utc_seconds_and_preserves_leap_spelling() {
        for (text, canonical, offset_seconds) in [
            ("2000-02-29T03:04:05Z", "2000-02-29T03:04:05Z", 0),
            (
                "1970-01-01 01:00:00.999+01:00",
                "1970-01-01T00:00:00Z",
                3_600,
            ),
            ("1969-12-31t23:59:60.5z", "1969-12-31T23:59:60Z", 0),
            (
                "1970-01-01T04:14:60.123+04:15",
                "1969-12-31T23:59:60Z",
                15_300,
            ),
            ("1970-01-01T00:00:00−00:01", "1970-01-01T00:01:00Z", -60),
            ("1970-01-01T00:00:00-00:00", "1970-01-01T00:00:00Z", 0),
            ("0000-01-01T00:00:00+00:01", "-0001-12-31T23:59:00Z", 60),
            ("9999-12-31T23:59:59-00:01", "+10000-01-01T00:00:59Z", -60),
        ] {
            let (parsed, offset) = CustodyTimestamp::parse(text).unwrap();
            assert_eq!(parsed.utc_seconds_text(), canonical, "{text}");
            assert_eq!(offset, offset_seconds, "{text}");
        }
    }

    #[test]
    fn legacy_duration_preserves_endpoint_leaps_and_fraction_truncation() {
        for (later, earlier, seconds) in [
            ("2017-01-01T00:01:00Z", "2017-01-01T00:00:59Z", 1),
            ("2017-01-01T00:00:60Z", "2017-01-01T00:00:59Z", 1),
            ("2017-01-01T00:01:00Z", "2017-01-01T00:00:60Z", 1),
            ("2017-01-01T00:00:00Z", "2016-12-31T23:59:60Z", 0),
            ("2017-01-01T00:00:60Z", "2016-12-31T23:59:60Z", 59),
            ("2017-01-01T00:00:01.1Z", "2017-01-01T00:00:00.9Z", 0),
            ("2017-01-01T00:00:02.1Z", "2017-01-01T00:00:00.9Z", 1),
            (
                "9999-12-31T23:59:59Z",
                "0000-01-01T00:00:00Z",
                315_569_519_999,
            ),
        ] {
            let later = CustodyTimestamp::parse(later).unwrap().0;
            let earlier = CustodyTimestamp::parse(earlier).unwrap().0;
            assert!(later > earlier);
            assert_eq!(later.whole_seconds_since(earlier), seconds);
            assert_eq!(earlier.whole_seconds_since(later), -seconds);
        }
    }
}
