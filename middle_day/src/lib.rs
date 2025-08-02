use chrono::Datelike;
use chrono::{NaiveDate, Weekday};
pub fn middle_day(year: u32) -> Option<Weekday> {
    let days_in_year = if is_leap_year(year) { 366 } else { 365 };

    if days_in_year % 2 == 0 {
        return None;
    }
    
    let middle_day_num = (days_in_year + 1) / 2;
    
    let date = NaiveDate::from_yo_opt(year as i32, middle_day_num)?;
    
    Some(date.weekday())
    
}


pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0) && (year % 100 != 0 || year % 400 == 0)

}