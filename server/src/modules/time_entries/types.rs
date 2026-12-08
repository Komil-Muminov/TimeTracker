use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::shared::filter::PeriodFilterQuery;
use crate::shared::pagination::PageQuery;
use crate::shared::validation::{
    IdRule, TextRule, optional_datetime, required_datetime, required_id, required_text,
};

const EMPLOYEE_ID_RULE: IdRule = IdRule {
    required_message: "Идентификатор сотрудника обязателен",
    invalid_message: "Некорректный идентификатор сотрудника",
};
const TASK_RULE: TextRule = TextRule {
    label: "Описание задачи",
    max_len: 1000,
    required_message: "Описание задачи обязательно",
};
const START_TIME_REQUIRED_MESSAGE: &str = "Время начала обязательно";
const END_TIME_REQUIRED_MESSAGE: &str = "Время окончания обязательно";
const END_BEFORE_START_MESSAGE: &str = "Время окончания должно быть позже времени начала";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(type_name = "time_entry_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum TimeEntryStatus {
    Running,
    Completed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntry {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub employee_name: String,
    pub task_description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub duration_seconds: i64,
    pub status: TimeEntryStatus,
    pub created_at: DateTime<Utc>,
    pub auto_stopped: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartTimerDto {
    #[serde(default)]
    pub employee_id: Option<String>,
    #[serde(default)]
    pub task_description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualEntryDto {
    #[serde(default)]
    pub employee_id: Option<String>,
    #[serde(default)]
    pub task_description: Option<String>,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub end_time: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTimeEntryDto {
    #[serde(default)]
    pub task_description: Option<String>,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub end_time: Option<String>,
}

#[derive(Debug)]
pub struct TimeEntryChanges {
    pub task_description: String,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}

#[derive(Debug)]
pub struct NewTimer {
    pub employee_id: Uuid,
    pub task_description: String,
}

#[derive(Debug)]
pub struct NewManualEntry {
    pub employee_id: Uuid,
    pub task_description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

impl StartTimerDto {
    pub fn validate(self) -> AppResult<NewTimer> {
        Ok(NewTimer {
            employee_id: required_id(self.employee_id, &EMPLOYEE_ID_RULE)?,
            task_description: required_text(self.task_description, &TASK_RULE)?,
        })
    }
}

impl ManualEntryDto {
    pub fn validate(self) -> AppResult<NewManualEntry> {
        let entry = NewManualEntry {
            employee_id: required_id(self.employee_id, &EMPLOYEE_ID_RULE)?,
            task_description: required_text(self.task_description, &TASK_RULE)?,
            start_time: required_datetime(self.start_time, START_TIME_REQUIRED_MESSAGE)?,
            end_time: required_datetime(self.end_time, END_TIME_REQUIRED_MESSAGE)?,
        };
        match entry.end_time > entry.start_time {
            true => Ok(entry),
            false => Err(AppError::validation(END_BEFORE_START_MESSAGE)),
        }
    }
}

impl UpdateTimeEntryDto {
    pub fn validate(self) -> AppResult<TimeEntryChanges> {
        Ok(TimeEntryChanges {
            task_description: required_text(self.task_description, &TASK_RULE)?,
            start_time: optional_datetime(self.start_time)?,
            end_time: optional_datetime(self.end_time)?,
        })
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct TimeEntrySearchQuery {
    #[serde(flatten)]
    pub period: PeriodFilterQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}
