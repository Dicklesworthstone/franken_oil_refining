use forl_types::UtcInstant;

/// The first moment of a civil day, UTC.
///
/// # Panics
///
/// If the calendar has no such day, or if it lies outside the years 1678 to 2261, which nanoseconds in 64 bits can count.
pub const fn day(year: i64, month: i64, day: i64) -> UtcInstant {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + leap as i64,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    assert!(1678 <= year && year <= 2261, "a year that can be counted");
    assert!(1 <= month && month <= 12, "a month from 1 to 12");
    assert!(1 <= day && day <= days, "a day of that month");
    // Years begin in March here, so that a leap day is the last of its year.
    let year = if month > 2 { year } else { year - 1 };
    let of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let days = year * 365 + year / 4 - year / 100 + year / 400 + of_year - 719_468;
    UtcInstant(days * 86_400 * 1_000_000_000)
}
