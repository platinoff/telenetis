use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TimezoneStore {
    user_tz: HashMap<String, TimeZone>,
}

impl Default for TimezoneStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TimezoneStore {
    pub fn new() -> Self {
        Self {
            user_tz: HashMap::new(),
        }
    }

    pub fn set_user_tz(&mut self, user_id: &str, tz: TimeZone) {
        self.user_tz.insert(user_id.to_string(), tz);
    }

    pub fn get_user_tz(&self, user_id: &str) -> TimeZone {
        self.user_tz.get(user_id).cloned().unwrap_or(TimeZone::UTC)
    }

    pub fn convert_event_time(&self, event_ts: Timestamp, user_id: &str) -> String {
        let tz = self.get_user_tz(user_id);
        event_ts
            .to_zoned_datetime(tz)
            .strftime("%Y-%m-%d %H:%M:%S %Z")
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tz_is_utc() {
        let store = TimezoneStore::new();
        assert_eq!(store.get_user_tz("unknown"), TimeZone::UTC);
    }

    #[test]
    fn set_and_get_tz() {
        let mut store = TimezoneStore::new();
        store.set_user_tz("user1", TimeZone::get("EST").unwrap());
        assert_eq!(store.get_user_tz("user1"), TimeZone::get("EST").unwrap());
    }

    #[test]
    fn convert_time_contains_year() {
        let store = TimezoneStore::new();
        let ts: Timestamp = "2026-08-26T12:00:00Z".parse().unwrap();
        let s = store.convert_event_time(ts, "unknown");
        assert!(s.contains("2026"));
        assert!(s.contains("UTC"));
    }
}
