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
}
