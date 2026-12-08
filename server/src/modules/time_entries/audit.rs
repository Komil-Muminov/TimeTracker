use serde_json::json;
use uuid::Uuid;

use super::types::{TimeEntry, TimeEntryStatus};
use crate::modules::audit::{AuditEntity, Auditable, Snapshot};

impl Auditable for TimeEntry {
    const ENTITY: AuditEntity = AuditEntity::TimeEntry;

    fn audit_id(&self) -> Uuid {
        self.id
    }

    fn audit_label(&self) -> String {
        format!("{} — {}", self.employee_name, self.task_description)
    }

    fn audit_snapshot(&self) -> Snapshot {
        let snapshot = json!({
            "taskDescription": self.task_description,
            "startTime": self.start_time,
            "endTime": self.end_time,
            "durationSeconds": self.duration_seconds,
            "status": self.status,
            "autoStopped": self.auto_stopped,
        });
        snapshot.as_object().cloned().unwrap_or_default()
    }
}

pub fn as_running(entry: &TimeEntry) -> TimeEntry {
    TimeEntry {
        end_time: None,
        duration_seconds: 0,
        status: TimeEntryStatus::Running,
        auto_stopped: false,
        ..entry.clone()
    }
}
