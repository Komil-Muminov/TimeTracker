use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

const INVALID_DATE_MESSAGE: &str = "Некорректный формат времени";
const INVALID_PERIOD_MESSAGE: &str = "Дата начала периода должна быть раньше даты окончания";

pub struct TextRule {
    pub label: &'static str,
    pub max_len: usize,
    pub required_message: &'static str,
}

pub struct IdRule {
    pub required_message: &'static str,
    pub invalid_message: &'static str,
}

pub fn required_text(value: Option<String>, rule: &TextRule) -> AppResult<String> {
    let text = value
        .map(|raw| raw.trim().to_owned())
        .filter(|trimmed| !trimmed.is_empty())
        .ok_or_else(|| AppError::validation(rule.required_message))?;

    if text.chars().count() > rule.max_len {
        return Err(AppError::validation(format!(
            "Поле «{}» не должно превышать {} символов",
            rule.label, rule.max_len
        )));
    }

    Ok(text)
}

pub fn required_id(value: Option<String>, rule: &IdRule) -> AppResult<Uuid> {
    optional_id(value, rule.invalid_message)?.ok_or_else(|| AppError::validation(rule.required_message))
}

pub fn optional_id(value: Option<String>, invalid_message: &str) -> AppResult<Option<Uuid>> {
    non_empty(value)
        .map(|raw| Uuid::parse_str(&raw).map_err(|_| AppError::validation(invalid_message)))
        .transpose()
}

pub fn required_datetime(value: Option<String>, required_message: &str) -> AppResult<DateTime<Utc>> {
    optional_datetime(value)?.ok_or_else(|| AppError::validation(required_message))
}

pub fn optional_datetime(value: Option<String>) -> AppResult<Option<DateTime<Utc>>> {
    non_empty(value)
        .map(|raw| {
            DateTime::parse_from_rfc3339(&raw)
                .map(|parsed| parsed.with_timezone(&Utc))
                .map_err(|_| AppError::validation(INVALID_DATE_MESSAGE))
        })
        .transpose()
}

pub fn ensure_period(start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>) -> AppResult<()> {
    match (start, end) {
        (Some(start), Some(end)) if start > end => Err(AppError::validation(INVALID_PERIOD_MESSAGE)),
        _ => Ok(()),
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|raw| raw.trim().to_owned())
        .filter(|trimmed| !trimmed.is_empty())
}
