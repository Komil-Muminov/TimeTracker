use chrono::{DateTime, Duration, DurationRound, SecondsFormat, Utc};

pub struct Clock {
    base: DateTime<Utc>,
}

impl Clock {
    pub fn now() -> Self {
        let base = Utc::now().duration_trunc(Duration::seconds(1)).unwrap_or_else(|_| Utc::now());
        Self { base }
    }

    pub fn ago(&self, minutes: i64) -> String {
        iso(self.base - Duration::minutes(minutes))
    }

    pub fn ahead(&self, minutes: i64) -> String {
        iso(self.base + Duration::minutes(minutes))
    }
}

pub fn iso(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Secs, true)
}
