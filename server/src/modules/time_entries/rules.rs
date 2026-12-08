use chrono::{DateTime, Duration, Utc};

use super::types::{TimeEntryChanges, TimeEntryStatus};
use crate::error::{AppError, AppResult};

const CLOCK_SKEW: Duration = Duration::minutes(1);
const MAX_ENTRY_HOURS: i64 = 24;
const RUNNING_TIME_LOCKED_MESSAGE: &str = "У активного таймера можно изменить только описание задачи";
const COMPLETED_TIME_REQUIRED_MESSAGE: &str = "Укажите время начала и окончания";
const END_BEFORE_START_MESSAGE: &str = "Время окончания должно быть позже времени начала";
const FUTURE_TIME_MESSAGE: &str = "Нельзя указывать время в будущем";
const ALREADY_RUNNING_MESSAGE: &str = "У сотрудника уже запущен таймер. Завершите текущий таймер перед запуском нового.";
const OVERLAP_MESSAGE: &str = "Время пересекается с другой записью этого сотрудника";

pub fn ensure_valid_period(start: DateTime<Utc>, end: DateTime<Utc>) -> AppResult<()> {
    if end <= start {
        return Err(AppError::validation(END_BEFORE_START_MESSAGE));
    }
    if end > Utc::now() + CLOCK_SKEW {
        return Err(AppError::validation(FUTURE_TIME_MESSAGE));
    }
    match end - start <= Duration::hours(MAX_ENTRY_HOURS) {
        true => Ok(()),
        false => Err(AppError::validation(format!(
            "Одна запись не может быть длиннее {MAX_ENTRY_HOURS} часов"
        ))),
    }
}

pub fn ensure_time_changes_allowed(status: TimeEntryStatus, changes: &TimeEntryChanges) -> AppResult<()> {
    match (status, changes.start_time, changes.end_time) {
        (TimeEntryStatus::Running, None, None) => Ok(()),
        (TimeEntryStatus::Running, _, _) => Err(AppError::validation(RUNNING_TIME_LOCKED_MESSAGE)),
        (TimeEntryStatus::Completed, Some(start), Some(end)) => ensure_valid_period(start, end),
        (TimeEntryStatus::Completed, _, _) => Err(AppError::validation(COMPLETED_TIME_REQUIRED_MESSAGE)),
    }
}

pub fn map_write_error(err: sqlx::Error) -> AppError {
    let app_error = AppError::from(err);
    if app_error.is_unique_violation() {
        return AppError::conflict(ALREADY_RUNNING_MESSAGE);
    }
    match app_error.is_exclusion_violation() {
        true => AppError::conflict(OVERLAP_MESSAGE),
        false => app_error,
    }
}
