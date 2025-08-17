use std::collections::HashMap;
use json::JsonValue;
use chrono::{DateTime, Utc, Datelike};

/// رجع عدد الكوميتيز لكل author (GitHub login)
pub fn commits_per_author(data: &JsonValue) -> HashMap<String, u32> {
    let mut map = HashMap::new();

    if let JsonValue::Array(commits) = data {
        for commit in commits {
            // path ديال author.login
            let author_login = commit["author"]["login"].as_str().unwrap_or("unknown");
            *map.entry(author_login.to_string()).or_insert(0) += 1;
        }
    }

    map
}

/// رجع عدد الكوميتيز لكل week (مثال: "2020-W36")
pub fn commits_per_week(data: &JsonValue) -> HashMap<String, u32> {
    let mut map = HashMap::new();

    if let JsonValue::Array(commits) = data {
        for commit in commits {
            if let Some(date_str) = commit["commit"]["author"]["date"].as_str() {
                // parse ISO 8601 datetime
                if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
                    let dt_utc: DateTime<Utc> = dt.with_timezone(&Utc);
                    let iso_week = dt_utc.iso_week();
                    let key = format!("{}-W{}", iso_week.year(), iso_week.week());
                    *map.entry(key).or_insert(0) += 1;
                }
            }
        }
    }

    map
}
