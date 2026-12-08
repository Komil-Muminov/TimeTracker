use serde_json::{Value, json};
use sqlx::{PgExecutor, PgPool};

use super::db;
use super::diff::{diff, has_changes};
use super::types::{Actor, AuditAction, AuditRecord, AuditSearchQuery, Auditable, NewAuditRecord};
use crate::error::AppResult;
use crate::shared::pagination::Page;

const SECRET_MARKER: &str = "изменён";

pub fn changes<T: Auditable>(before: Option<&T>, after: Option<&T>) -> Value {
    let before = before.map(Auditable::audit_snapshot);
    let after = after.map(Auditable::audit_snapshot);
    diff(before.as_ref(), after.as_ref())
}

pub fn mark_secret_changed(changes: &mut Value, field: &str) {
    if let Some(fields) = changes.as_object_mut() {
        fields.insert(field.to_owned(), json!({ "from": null, "to": SECRET_MARKER }));
    }
}

pub async fn record<T: Auditable>(
    executor: impl PgExecutor<'_>,
    actor: &Actor,
    action: AuditAction,
    subject: &T,
    changes: Value,
) -> AppResult<()> {
    if action == AuditAction::Update && !has_changes(&changes) {
        return Ok(());
    }
    let record = NewAuditRecord {
        entity_type: T::ENTITY,
        entity_id: subject.audit_id(),
        entity_label: subject.audit_label(),
        action,
        changes,
    };
    Ok(db::insert(executor, actor, &record).await?)
}

pub async fn search(pool: &PgPool, query: AuditSearchQuery) -> AppResult<Page<AuditRecord>> {
    let filter = query.validate()?;
    let items = db::search(pool, &filter).await?;
    let total = db::count(pool, &filter).await?;
    Ok(filter.pagination.into_page(items, total))
}
