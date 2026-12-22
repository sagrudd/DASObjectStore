//! Internal authority timestamp compatibility shared by DAS workspace crates.

use std::fmt;

use time::{Date, Month, UtcOffset};

/// Separate components avoid carrying leap nanoseconds into the next second.
/// A parsed leap second sorts after the ordinary second but before the next
/// minute, including when two callers express the same instant in different offsets.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Timestamp {
    seconds: i64,
    nanoseconds: u32,
}

impl Timestamp {
    /// UTC epoch seconds, without carrying the legacy leap marker forward.
    pub fn unix_seconds(self) -> i64 {
        self.seconds
    }

    /// Legacy nanoseconds, including an extra second for :60.
    pub fn subsec_nanoseconds(self) -> u32 {
        self.nanoseconds
    }

    /// Proleptic Gregorian UTC date, including years reached by offset conversion.
    pub fn utc_date(self) -> (i64, u32, u32) {
        super::civil_from_days(self.seconds.div_euclid(super::SECONDS_PER_DAY))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimestampError {
    Invalid,
    OutOfRange,
    TooShort,
    Trailing,
}

impl fmt::Display for TimestampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Invalid => "input contains invalid characters",
            Self::OutOfRange => "input is out of range",
            Self::TooShort => "premature end of input",
            Self::Trailing => "trailing input",
        })
    }
}

/// Parse exactly the spelling accepted by the previous RFC 3339 parser.
/// Validate the calendar and clock with `time`; retain the previous parser's
/// separators, diagnostic classes and subsecond precision.
pub fn parse_rfc3339(text: &str) -> Result<Timestamp, TimestampError> {
    parse_rfc3339_with_offset(text).map(|(timestamp, _)| timestamp)
}

/// Also returns the original UTC offset in signed seconds, for existing UTC-only gates.
pub fn parse_rfc3339_with_offset(text: &str) -> Result<(Timestamp, i32), TimestampError> {
    use TimestampError::{OutOfRange, TooShort};

    if text.len() < 19 {
        return Err(TooShort);
    }
    let mut input = Input(text.as_bytes());
    let year = input.digits(4)? as i32;
    input.separator(b"-")?;
    let month = input.digits(2)? as u8;
    input.separator(b"-")?;
    let day = input.digits(2)? as u8;
    let month = Month::try_from(month).map_err(|_| OutOfRange)?;
    let date = Date::from_calendar_date(year, month, day).map_err(|_| OutOfRange)?;

    input.separator(b"Tt ")?;
    let hour = input.digits(2)? as u8;
    input.separator(b":")?;
    let minute = input.digits(2)? as u8;
    input.separator(b":")?;
    let second = input.digits(2)? as u8;
    let fraction = input.fraction()?;
    let leap = second == 60;
    // Validate ordinary local time first. Keep the leap marker separately even
    // for historical inputs with :60 outside a physical leap minute.
    let date_time = date
        .with_hms(hour, minute, if leap { 59 } else { second })
        .map_err(|_| OutOfRange)?;
    let offset = input.offset()?;
    Ok((
        Timestamp {
            seconds: date_time.assume_offset(offset).unix_timestamp(),
            nanoseconds: fraction + if leap { 1_000_000_000 } else { 0 },
        },
        offset.whole_seconds(),
    ))
}

struct Input<'a>(&'a [u8]);

impl Input<'_> {
    fn digits(&mut self, width: usize) -> Result<u32, TimestampError> {
        let (head, rest) = self
            .0
            .split_at_checked(width)
            .ok_or(TimestampError::TooShort)?;
        let mut value = 0;
        for &byte in head {
            if !byte.is_ascii_digit() {
                return Err(TimestampError::Invalid);
            }
            value = value * 10 + u32::from(byte - b'0');
        }
        self.0 = rest;
        Ok(value)
    }

    fn separator(&mut self, allowed: &[u8]) -> Result<(), TimestampError> {
        match self.0.split_first() {
            Some((byte, rest)) if allowed.contains(byte) => {
                self.0 = rest;
                Ok(())
            }
            Some(_) => Err(TimestampError::Invalid),
            None => Err(TimestampError::TooShort),
        }
    }

    fn fraction(&mut self) -> Result<u32, TimestampError> {
        let Some(rest) = self.0.strip_prefix(b".") else {
            return Ok(0);
        };
        self.0 = rest;
        let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if digits == 0 {
            return Err(if rest.is_empty() {
                TimestampError::TooShort
            } else {
                TimestampError::Invalid
            });
        }
        let significant = digits.min(9);
        let value = self.digits(significant)?;
        // Digits beyond nine are consumed, not rounded.
        self.0 = &rest[digits..];
        Ok(value * 10u32.pow(9 - significant as u32))
    }

    fn offset(mut self) -> Result<UtcOffset, TimestampError> {
        use TimestampError::{Invalid, OutOfRange, TooShort, Trailing};

        let sign = match self.0 {
            [b'Z' | b'z'] => return Ok(UtcOffset::UTC),
            [b'Z' | b'z', ..] => return Err(Trailing),
            [b'+', rest @ ..] => {
                self.0 = rest;
                1
            }
            [b'-', rest @ ..] => {
                self.0 = rest;
                -1
            }
            [] => return Err(TooShort),
            _ => {
                self.0 = self.0.strip_prefix("−".as_bytes()).ok_or(Invalid)?;
                -1
            }
        };
        let hours = self.digits(2)? as i32;
        self.separator(b":")?;
        let minutes = self.digits(2)? as i32;
        if minutes > 59 {
            return Err(OutOfRange);
        }
        if !self.0.is_empty() {
            return Err(Trailing);
        }
        // UtcOffset in time can represent much larger offsets. The previous
        // parser's RFC 3339 range was strictly -23:59 through +23:59.
        if hours > 23 {
            return Err(OutOfRange);
        }
        UtcOffset::from_whole_seconds(sign * (hours * 3600 + minutes * 60)).map_err(|_| OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_legacy_utc_precision_and_leap_ordering() {
        for (text, seconds, nanoseconds) in [
            ("1970-01-01T00:00:00Z", 0, 0),
            ("1969-12-31t23:59:59.999999999999Z", -1, 999_999_999),
            ("1970-01-01 00:00:00.123456789999z", 0, 123_456_789),
            ("1970-01-01T00:00:00.1−00:01", 60, 100_000_000),
            ("1970-01-01T00:00:00-00:00", 0, 0),
            ("1970-01-01T00:00:00+23:59", -86_340, 0),
            ("1970-01-01T04:14:60.123+04:15", -1, 1_123_000_000),
            ("1970-01-01T00:00:60.9Z", 59, 1_900_000_000),
            ("2000-02-29T00:00:00Z", 951_782_400, 0),
            ("0000-01-01T00:00:00+23:59", -62_167_305_540, 0),
            ("9999-12-31T23:59:59-23:59", 253_402_387_139, 0),
        ] {
            assert_eq!(
                parse_rfc3339(text),
                Ok(Timestamp {
                    seconds,
                    nanoseconds
                }),
                "{text}"
            );
        }

        let parse = |text| parse_rfc3339(text).unwrap();
        assert_eq!(
            parse("1970-01-01T04:14:60.123+04:15"),
            parse("1969-12-31T23:59:60.123Z"),
        );
        assert!(parse("1969-12-31T23:59:59.999999999Z") < parse("1969-12-31T23:59:60Z"));
        assert!(parse("1969-12-31T23:59:60.999999999Z") < parse("1970-01-01T00:00:00Z"));
        assert!(parse("1970-01-01T00:00:00Z") < parse("1970-01-01T00:00:00.000000001Z"));
    }

    #[test]
    fn keeps_legacy_timestamp_rejection_classes() {
        use TimestampError::*;

        for (text, error) in [
            ("1970-01-01T00:00", TooShort),
            ("1970-01-01T00:00:00.", TooShort),
            ("1970-01-01T00:00:00.1", TooShort),
            ("1970-01-01T00:00:00+00:", TooShort),
            ("1970-01-01X00:00:00Z", Invalid),
            ("1970-01-01T00:00:00.Z", Invalid),
            ("1970-01-01T00:00:00.１２Z", Invalid),
            ("1970-01-01T00:00:00−0000", Invalid),
            ("1970-01-01T00:00:00＋00:00", Invalid),
            ("1970-01-01T00:00:00Z ", Trailing),
            ("1970-01-01T00:00:00+24:00Z", Trailing),
            ("1970-01-01T00:00:00+24:00", OutOfRange),
            ("1970-01-01T00:00:00+00:60Z", OutOfRange),
            ("1970-01-01T24:00:00Z", OutOfRange),
            ("1970-01-01T00:60:00Z", OutOfRange),
            ("1970-01-01T00:00:61Z", OutOfRange),
            ("1900-02-29T00:00:00Z", OutOfRange),
        ] {
            assert_eq!(parse_rfc3339(text), Err(error), "{text}");
        }
        assert_eq!(Invalid.to_string(), "input contains invalid characters");
        assert_eq!(OutOfRange.to_string(), "input is out of range");
        assert_eq!(TooShort.to_string(), "premature end of input");
        assert_eq!(Trailing.to_string(), "trailing input");
    }
}
