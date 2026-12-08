use serde::Deserialize;

use super::types::TimeEntryStatus;
use crate::error::{AppError, AppResult};
use crate::shared::filter::{PeriodFilter, PeriodFilterQuery};
use crate::shared::pagination::PageQuery;
use crate::shared::sort::{SortKey, SortOrder, SortQuery, Sorting};
use crate::shared::text_filter::like_pattern;

const INVALID_STATUS_MESSAGE: &str = "Статус записи должен быть running или completed";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeEntrySort {
    StartTime,
    DurationSeconds,
    EmployeeName,
    TaskDescription,
}

impl SortKey for TimeEntrySort {
    const DEFAULT: Self = TimeEntrySort::StartTime;
    const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
    const ALL: &'static [Self] = &[
        TimeEntrySort::StartTime,
        TimeEntrySort::DurationSeconds,
        TimeEntrySort::EmployeeName,
        TimeEntrySort::TaskDescription,
    ];

    fn as_str(&self) -> &'static str {
        match self {
            TimeEntrySort::StartTime => "startTime",
            TimeEntrySort::DurationSeconds => "durationSeconds",
            TimeEntrySort::EmployeeName => "employeeName",
            TimeEntrySort::TaskDescription => "taskDescription",
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntryKeysQuery {
    #[serde(flatten)]
    pub period: PeriodFilterQuery,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct TimeEntrySearchQuery {
    #[serde(flatten)]
    pub keys: TimeEntryKeysQuery,
    #[serde(flatten)]
    pub sort: SortQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Clone)]
pub struct TimeEntryFilter {
    pub period: PeriodFilter,
    pub status: Option<TimeEntryStatus>,
    pub task: Option<String>,
    pub sorting: Sorting<TimeEntrySort>,
}

impl TimeEntryKeysQuery {
    pub fn validate(self, sorting: Sorting<TimeEntrySort>) -> AppResult<TimeEntryFilter> {
        Ok(TimeEntryFilter {
            period: self.period.validate()?,
            status: parse_status(self.status)?,
            task: like_pattern(self.task)?,
            sorting,
        })
    }
}

fn parse_status(raw: Option<String>) -> AppResult<Option<TimeEntryStatus>> {
    match raw.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some("running") => Ok(Some(TimeEntryStatus::Running)),
        Some("completed") => Ok(Some(TimeEntryStatus::Completed)),
        Some(_) => Err(AppError::validation(INVALID_STATUS_MESSAGE)),
    }
}
