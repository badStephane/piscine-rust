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
