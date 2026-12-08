use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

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
