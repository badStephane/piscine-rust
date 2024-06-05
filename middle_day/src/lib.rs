extern crate chrono;
use chrono::{Datelike, NaiveDate, Weekday as wd};

pub fn middle_day(year: i32) -> Option<wd> {
    let start_date = NaiveDate::from_ymd_opt(year, 1, 1)?;
    let end_date = NaiveDate::from_ymd_opt(year + 1, 1, 1)?;
    let duration = end_date.signed_duration_since(start_date).num_days();

    if duration % 2 == 0 {
        return None;
    }

    let middle_day = start_date + chrono::Duration::days(duration / 2);
    Some(middle_day.weekday())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_middle_day() {
        assert_eq!(middle_day(1022), Some(wd::Tue));
        assert_eq!(middle_day(2023), Some(wd::Sun)); // Verify 2023
        assert_eq!(middle_day(2024), None); // Leap year with even days
    }
}
