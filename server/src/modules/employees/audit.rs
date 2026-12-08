use serde_json::json;
use uuid::Uuid;

use super::types::Employee;
use crate::modules::audit::{AuditEntity, Auditable, Snapshot};

impl Auditable for Employee {
    const ENTITY: AuditEntity = AuditEntity::Employee;

    fn audit_id(&self) -> Uuid {
        self.id
    }

    fn audit_label(&self) -> String {
        self.name.clone()
    }

    fn audit_snapshot(&self) -> Snapshot {
        let snapshot = json!({
            "name": self.name,
            "position": self.position,
            "department": self.department,
            "login": self.login,
            "isActive": self.is_active,
        });
        snapshot.as_object().cloned().unwrap_or_default()
    }
}
