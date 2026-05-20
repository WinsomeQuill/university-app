use chrono::{Datelike, Local, Weekday};

// Вспомогательная функция для получения сегодняшнего дня недели
pub fn current_weekday() -> i32 {
    let weekday = Local::now().weekday();
    match weekday {
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
        Weekday::Sun => 7,
    }
}
