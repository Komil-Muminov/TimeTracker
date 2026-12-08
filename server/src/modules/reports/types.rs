use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::filter::PeriodFilterQuery;
use crate::shared::pagination::{Page, PageQuery};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeReportSummary {
    pub employee_id: Uuid,
    pub employee_name: String,
    pub position: String,
    pub department: String,
    pub total_duration_seconds: i64,
    pub completed_tasks_count: i64,
    pub has_active_timer: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyReportRow {
    pub employee_id: Uuid,
    pub employee_name: String,
    pub day: NaiveDate,
    pub total_duration_seconds: i64,
    pub entries_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePoint {
    pub day: NaiveDate,
    pub total_duration_seconds: i64,
    pub entries_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportTotals {
    pub employees_count: i64,
    pub total_seconds: i64,
    pub total_tasks: i64,
    pub active_count: i64,
    pub max_duration_seconds: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryReport {
    #[serde(flatten)]
    pub page: Page<EmployeeReportSummary>,
    pub totals: ReportTotals,
}

#[derive(Debug, Default, Deserialize)]
pub struct ReportPageQuery {
    #[serde(flatten)]
    pub period: PeriodFilterQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}
