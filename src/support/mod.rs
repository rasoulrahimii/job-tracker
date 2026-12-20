pub mod webauthn;

pub use job_tracker_core::spreadsheet;

use job_tracker_core::Day;
use laravel::time::civil::{self, Date};

/// Dates cross between the framework's calendar type and the core crate's plain `Day`.
pub fn date(day: Day) -> Date {
    civil::date(
        i16::try_from(day.year).unwrap_or(i16::MAX),
        day.month.cast_signed(),
        day.day.cast_signed(),
    )
}

pub fn day(date: Date) -> Option<Day> {
    Day::new(
        i32::from(date.year()),
        date.month().cast_unsigned(),
        date.day().cast_unsigned(),
    )
}
