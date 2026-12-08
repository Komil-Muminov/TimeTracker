use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::shared::search::search_pattern;
use crate::shared::validation::{ensure_period, optional_datetime, optional_id};

const INVALID_EMPLOYEE_ID_MESSAGE: &str = "Некорректный идентификатор сотрудника";
const INVALID_TIMEZONE_MESSAGE: &str = "Некорректный часовой пояс";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodFilterQuery {
    #[serde(default)]
    pub employee_id: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PeriodFilter {
    pub employee_id: Option<Uuid>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub timezone: Tz,
    pub search: Option<String>,
}

impl PeriodFilterQuery {
    pub fn validate(self) -> AppResult<PeriodFilter> {
        let filter = PeriodFilter {
            employee_id: optional_id(self.employee_id, INVALID_EMPLOYEE_ID_MESSAGE)?,
            start_date: optional_datetime(self.start_date)?,
            end_date: optional_datetime(self.end_date)?,
            timezone: parse_timezone(self.timezone)?,
            search: search_pattern(self.q)?,
        };
        ensure_period(filter.start_date, filter.end_date)?;
        Ok(filter)
    }
}

fn parse_timezone(value: Option<String>) -> AppResult<Tz> {
    match value.map(|raw| raw.trim().to_owned()).filter(|raw| !raw.is_empty()) {
        None => Ok(Tz::UTC),
        Some(raw) => raw.parse().map_err(|_| AppError::validation(INVALID_TIMEZONE_MESSAGE)),
    }
}
