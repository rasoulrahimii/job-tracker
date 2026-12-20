use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A calendar date without a time, written as `2026-03-04`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Day {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };

        ((1900..=2200).contains(&year) && (1..=days).contains(&day)).then_some(Self { year, month, day })
    }

    /// Read a date written as `2026-03-04`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;

        Self::new(year, month, day)
    }

    pub fn plus_days(self, days: i64) -> Self {
        Self::from_ordinal(self.ordinal() + days).unwrap_or(self)
    }

    pub fn minus_days(self, days: i64) -> Self {
        self.plus_days(-days)
    }

    /// Whole days since 1970-01-01, for date arithmetic.
    pub fn ordinal(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year.rem_euclid(400);
        let month = i64::from(self.month);
        let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

        era * 146_097 + day_of_era - 719_468
    }

    fn from_ordinal(ordinal: i64) -> Option<Self> {
        let shifted = ordinal + 719_468;
        let era = shifted.div_euclid(146_097);
        let day_of_era = shifted.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);

        Self::new(
            i32::try_from(year).ok()?,
            u8::try_from(month).ok()?,
            u8::try_from(day).ok()?,
        )
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Serialize for Day {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        Day::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("`{text}` is not a date like 2026-03-04")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u8, day: u8) -> Day {
        Day::new(year, month, day).unwrap()
    }

    #[test]
    fn impossible_dates_are_refused() {
        assert_eq!(Day::new(2025, 2, 29), None);
        assert_eq!(Day::new(2024, 2, 29), Some(day(2024, 2, 29)));
        assert_eq!(Day::new(2024, 13, 1), None);
        assert_eq!(Day::parse("2024-04-31"), None);
        assert_eq!(Day::parse("soon"), None);
    }

    #[test]
    fn dates_move_across_months_and_years() {
        assert_eq!(day(1970, 1, 1).ordinal(), 0);
        assert_eq!(day(2024, 2, 28).plus_days(2), day(2024, 3, 1));
        assert_eq!(day(2025, 1, 1).minus_days(1), day(2024, 12, 31));
        assert_eq!(day(2026, 12, 20).minus_days(60), day(2026, 10, 21));
        assert_eq!(day(2026, 3, 10).ordinal() - day(2026, 3, 1).ordinal(), 9);
    }

    #[test]
    fn dates_travel_as_text() {
        assert_eq!(serde_json::to_string(&day(2026, 3, 4)).unwrap(), "\"2026-03-04\"");
        assert_eq!(serde_json::from_str::<Day>("\"2026-03-04\"").unwrap(), day(2026, 3, 4));
        assert!(serde_json::from_str::<Day>("\"2026-02-30\"").is_err());
    }
}
