use serde::Deserialize;

use crate::error::AppResult;
use crate::shared::filter::{PeriodFilter, PeriodFilterQuery};
use crate::shared::pagination::PageQuery;
use crate::shared::sort::{SortKey, SortOrder, SortQuery};
use crate::shared::text_filter::like_pattern;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummarySort {
    TotalDurationSeconds,
    CompletedTasksCount,
    EmployeeName,
}

impl SortKey for SummarySort {
    const DEFAULT: Self = SummarySort::TotalDurationSeconds;
    const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
    const ALL: &'static [Self] =
        &[SummarySort::TotalDurationSeconds, SummarySort::CompletedTasksCount, SummarySort::EmployeeName];

    fn as_str(&self) -> &'static str {
        match self {
            SummarySort::TotalDurationSeconds => "totalDurationSeconds",
            SummarySort::CompletedTasksCount => "completedTasksCount",
            SummarySort::EmployeeName => "employeeName",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailySort {
    Day,
    TotalDurationSeconds,
    EmployeeName,
}

impl SortKey for DailySort {
    const DEFAULT: Self = DailySort::Day;
    const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
    const ALL: &'static [Self] = &[DailySort::Day, DailySort::TotalDurationSeconds, DailySort::EmployeeName];

    fn as_str(&self) -> &'static str {
        match self {
            DailySort::Day => "day",
            DailySort::TotalDurationSeconds => "totalDurationSeconds",
            DailySort::EmployeeName => "employeeName",
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportKeysQuery {
    #[serde(flatten)]
    pub period: PeriodFilterQuery,
    #[serde(default)]
    pub department: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ReportPageQuery {
    #[serde(flatten)]
    pub keys: ReportKeysQuery,
    #[serde(flatten)]
    pub sort: SortQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Clone)]
pub struct ReportFilter {
    pub period: PeriodFilter,
    pub department: Option<String>,
}

impl ReportKeysQuery {
    pub fn validate(self) -> AppResult<ReportFilter> {
        Ok(ReportFilter { period: self.period.validate()?, department: like_pattern(self.department)? })
    }
}
