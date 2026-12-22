//! Pure UTC instant for the non-production scoped read-back evidence port.

use crate::utc::timestamp_compat::parse_rfc3339;

const NANOS_PER_SECOND: u32 = 1_000_000_000;
// The former typed UTC calendar spanned -262143-01-01 through +262142-12-31.
const MIN_SECOND: i64 = -8_334_601_228_800;
const MAX_SECOND: i64 = 8_210_266_876_799;

/// Exact UTC parts for a synthetic read-back fixture, not an authority grant.
///
/// The fraction is separate from the Unix second. A legacy leap marker is
/// retained in values at or above one billion nanoseconds and never ordered
/// as the following Unix second. There is no signed or persisted wire codec
/// for the synthetic port.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SyntheticReadbackUtcInstant {
    seconds: i64,
    nanoseconds: u32,
}

impl SyntheticReadbackUtcInstant {
    /// Construct checked UTC parts without discarding a legacy leap marker.
    ///
    /// Programmatic input may carry the leap marker at any second, as the
    /// former typed UTC value could after a seconds-resolution offset. Text
    /// accepts legacy RFC3339 spellings only.
    #[must_use]
    pub fn from_unix_parts(seconds: i64, nanoseconds: u32) -> Option<Self> {
        if !(MIN_SECOND..=MAX_SECOND).contains(&seconds) || nanoseconds >= 2 * NANOS_PER_SECOND {
            return None;
        }
        Some(Self {
            seconds,
            nanoseconds,
        })
    }

    /// Parse a fixture time with the existing authority RFC3339 grammar.
    #[must_use]
    pub fn from_rfc3339(value: &str) -> Option<Self> {
        let timestamp = parse_rfc3339(value).ok()?;
        Self::from_unix_parts(timestamp.unix_seconds(), timestamp.subsec_nanoseconds())
    }

    /// Return the Unix second and exact fraction, including any leap marker.
    #[must_use]
    pub const fn unix_parts(self) -> (i64, u32) {
        (self.seconds, self.nanoseconds)
    }

    pub(super) fn checked_add_whole_seconds(self, seconds: u32) -> Option<Self> {
        // The former whole-positive-duration arithmetic stripped the leap
        // marker rather than carrying it into the next Unix second.
        let nanoseconds = if seconds == 0 {
            self.nanoseconds
        } else {
            self.nanoseconds % NANOS_PER_SECOND
        };
        Self::from_unix_parts(self.seconds.checked_add(i64::from(seconds))?, nanoseconds)
    }
}
