//! Small validated value types: IDs, timestamps, dates and format versions.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// The ID of a node, a project, a record or a passage: a ULID in uppercase.
///
/// The format never changes an ID once it is written (spec section 1.4).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(String);

/// The text is not a valid ULID.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a valid ULID")]
pub struct InvalidId(String);

const ULID_LEN: usize = 26;

impl Id {
    /// Makes a new ID from the current time and a random number.
    #[must_use]
    pub fn generate() -> Self {
        Self(ulid::Ulid::from_datetime(SystemTime::now()).to_string())
    }

    /// Parses an ID. Lowercase letters are accepted and become uppercase.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidId`] if the text is not 26 characters of Crockford
    /// base32 that start with a digit from 0 to 7.
    pub fn parse(text: &str) -> Result<Self, InvalidId> {
        if is_ulid_text(text) {
            Ok(Self(text.to_ascii_uppercase()))
        } else {
            Err(InvalidId(text.to_owned()))
        }
    }

    /// The ID as uppercase text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id({})", self.0)
    }
}

/// True if the text has the form of a ULID, in either case.
pub(crate) fn is_ulid_text(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == ULID_LEN
        && matches!(bytes[0], b'0'..=b'7')
        && bytes.iter().all(|byte| is_crockford(*byte))
}

fn is_crockford(byte: u8) -> bool {
    let upper = byte.to_ascii_uppercase();
    upper.is_ascii_digit()
        || (upper.is_ascii_uppercase() && !matches!(upper, b'I' | b'L' | b'O' | b'U'))
}

/// Finds the first ULID-shaped run of 26 characters in a text.
///
/// A run counts only if the characters around it are not letters or digits.
pub(crate) fn find_ulids(text: &str) -> Vec<Id> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut start = 0;
    while start + ULID_LEN <= bytes.len() {
        let end = start + ULID_LEN;
        let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if before_ok
            && after_ok
            && text.is_char_boundary(start)
            && text.is_char_boundary(end)
            && is_ulid_text(&text[start..end])
        {
            found.push(Id(text[start..end].to_ascii_uppercase()));
            start = end;
        } else {
            start += 1;
        }
    }
    found
}

/// A point in time, written as an RFC 3339 date and time (spec section 1.4).
///
/// The text is kept as it was read, so that a write gives the same bytes.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Timestamp(String);

/// The text is not a valid timestamp.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a valid timestamp")]
pub struct InvalidTimestamp(String);

impl Timestamp {
    /// The current time, in UTC, with the form `2026-12-07T10:15:00Z`.
    #[must_use]
    pub fn now() -> Self {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        Self::from_unix_seconds(seconds)
    }

    /// The time `seconds` after 1970-01-01T00:00:00Z, in UTC.
    #[must_use]
    pub fn from_unix_seconds(seconds: u64) -> Self {
        let days = seconds / 86_400;
        let rest = seconds % 86_400;
        let (year, month, day) = civil_from_days(days);
        Self(format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            rest / 3600,
            rest % 3600 / 60,
            rest % 60
        ))
    }

    /// Parses a timestamp with the form `YYYY-MM-DDTHH:MM:SS`, an optional
    /// fraction, and `Z` or an offset such as `+02:00`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidTimestamp`] if the text does not have this form.
    pub fn parse(text: &str) -> Result<Self, InvalidTimestamp> {
        if is_timestamp_text(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(InvalidTimestamp(text.to_owned()))
        }
    }

    /// The timestamp as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Days since 1970-01-01 to a civil date. The algorithm is the one of
/// Howard Hinnant for the proleptic Gregorian calendar.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 {
        month_part + 3
    } else {
        month_part - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

fn digits(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    bytes.iter().try_fold(0u32, |sum, digit| {
        sum.checked_mul(10)?.checked_add(u32::from(digit - b'0'))
    })
}

fn is_date_text(bytes: &[u8]) -> bool {
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let (Some(year), Some(month), Some(day)) = (
        digits(&bytes[0..4]),
        digits(&bytes[5..7]),
        digits(&bytes[8..10]),
    ) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let longest = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=longest).contains(&day)
}

fn is_timestamp_text(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 20 || !is_date_text(&bytes[..10]) || bytes[10] != b'T' {
        return false;
    }
    if bytes[13] != b':' || bytes[16] != b':' {
        return false;
    }
    let (Some(hour), Some(minute), Some(second)) = (
        digits(&bytes[11..13]),
        digits(&bytes[14..16]),
        digits(&bytes[17..19]),
    ) else {
        return false;
    };
    if hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let mut rest = &bytes[19..];
    if rest.first() == Some(&b'.') {
        let fraction = rest[1..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if fraction == 0 {
            return false;
        }
        rest = &rest[1 + fraction..];
    }
    match rest {
        b"Z" => true,
        [b'+' | b'-', h1, h2, b':', m1, m2] => {
            matches!(digits(&[*h1, *h2]), Some(hours) if hours < 24)
                && matches!(digits(&[*m1, *m2]), Some(minutes) if minutes < 60)
        }
        _ => false,
    }
}

/// A calendar date without a time, such as a deadline: `YYYY-MM-DD`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Date(String);

/// The text is not a valid date.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a valid date")]
pub struct InvalidDate(String);

impl Date {
    /// Parses a date with the form `YYYY-MM-DD`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidDate`] if the text is not a real calendar date.
    pub fn parse(text: &str) -> Result<Self, InvalidDate> {
        if is_date_text(text.as_bytes()) {
            Ok(Self(text.to_owned()))
        } else {
            Err(InvalidDate(text.to_owned()))
        }
    }

    /// The date as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The version of the format: `MAJOR.MINOR` (spec section 14.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct FormatVersion {
    /// The major number.
    pub major: u32,
    /// The minor number.
    pub minor: u32,
}

impl FormatVersion {
    /// The version that this crate reads and writes.
    pub const CURRENT: Self = Self { major: 0, minor: 1 };

    /// Parses `MAJOR.MINOR`. Each part is a number without leading zeros.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (major, minor) = text.split_once('.')?;
        let number = |part: &str| {
            let plain = part == "0" || !part.starts_with('0');
            if plain && part.bytes().all(|byte| byte.is_ascii_digit()) {
                part.parse::<u32>().ok()
            } else {
                None
            }
        };
        Some(Self {
            major: number(major)?,
            minor: number(minor)?,
        })
    }

    /// How a project of this version relates to the version of the crate
    /// (spec section 14.2).
    pub(crate) fn support(self) -> VersionSupport {
        let current = Self::CURRENT;
        if self == current {
            VersionSupport::Same
        } else if self.major == current.major && current.major > 0 && self.minor > current.minor {
            VersionSupport::NewerMinor
        } else if self > current {
            VersionSupport::TooNew
        } else {
            VersionSupport::TooOld
        }
    }
}

/// The result of comparing a project version with the version of the crate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum VersionSupport {
    Same,
    /// A newer minor number with the same major number, and the major number
    /// is not 0. The project opens for reading and writing.
    NewerMinor,
    TooNew,
    TooOld,
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_accepts_lowercase_and_writes_uppercase() {
        let id = Id::parse("01kazsp28027h6p3amkdqg6stt").expect("valid ULID");
        assert_eq!(id.as_str(), "01KAZSP28027H6P3AMKDQG6STT");
    }

    #[test]
    fn id_rejects_bad_text() {
        for text in [
            "",
            "short",
            "81KAZSP28027H6P3AMKDQG6STT",
            "01KAZSP28027H6P3AMKDQG6STU",
        ] {
            assert!(Id::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn generated_ids_are_valid_and_differ() {
        let first = Id::generate();
        let second = Id::generate();
        assert!(Id::parse(first.as_str()).is_ok());
        assert_ne!(first, second);
    }

    #[test]
    fn timestamp_from_unix_seconds() {
        assert_eq!(
            Timestamp::from_unix_seconds(0).as_str(),
            "1970-01-01T00:00:00Z"
        );
        assert_eq!(
            Timestamp::from_unix_seconds(1_796_638_500).as_str(),
            "2026-12-07T10:15:00Z"
        );
        assert_eq!(
            Timestamp::from_unix_seconds(951_782_400).as_str(),
            "2000-02-29T00:00:00Z"
        );
    }

    #[test]
    fn timestamp_parse() {
        for ok in ["2026-12-07T10:15:00Z", "2026-12-07T10:15:00.5+02:00"] {
            assert!(Timestamp::parse(ok).is_ok(), "{ok}");
        }
        for bad in [
            "2026-12-07",
            "2026-13-07T10:15:00Z",
            "2026-12-07T25:15:00Z",
            "2026-12-07 10:15:00Z",
        ] {
            assert!(Timestamp::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn date_parse() {
        assert!(Date::parse("2027-06-01").is_ok());
        assert!(Date::parse("2027-02-29").is_err());
        assert!(Date::parse("2028-02-29").is_ok());
    }

    #[test]
    fn version_parse() {
        assert_eq!(FormatVersion::parse("0.1"), Some(FormatVersion::CURRENT));
        for bad in ["", "1", "01.1", "0.01", "a.b", "1.2.3"] {
            assert_eq!(FormatVersion::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn find_ulids_in_names() {
        let ids = find_ulids("arrival-01KAZSP28027H6P3AMKDQG6STT (conflicted copy).md");
        assert_eq!(ids.len(), 1);
        assert!(find_ulids("x01KAZSP28027H6P3AMKDQG6STTx").is_empty());
    }
}
