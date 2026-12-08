use sqlx::PgExecutor;

use super::types::{Actor, AuditAction, AuditEntity, AuditFilter, AuditRecord, NewAuditRecord};

pub async fn insert(executor: impl PgExecutor<'_>, actor: &Actor, record: &NewAuditRecord) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO audit_log (entity_type, entity_id, entity_label, action, actor_user_id, actor_login, changes)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
        record.entity_type as AuditEntity,
        record.entity_id,
        record.entity_label,
        record.action as AuditAction,
        actor.user_id,
        actor.login,
        record.changes,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn search(executor: impl PgExecutor<'_>, filter: &AuditFilter) -> sqlx::Result<Vec<AuditRecord>> {
    sqlx::query_as!(
        AuditRecord,
        r#"
        SELECT a.id, a.entity_type AS "entity_type: AuditEntity", a.entity_id, a.entity_label,
               a.action AS "action: AuditAction", a.actor_login, a.changes, a.created_at
        FROM audit_log a
        WHERE ($1::audit_entity IS NULL OR a.entity_type = $1)
          AND ($2::uuid IS NULL OR a.entity_id = $2)
          AND ($3::timestamptz IS NULL OR a.created_at >= $3)
          AND ($4::timestamptz IS NULL OR a.created_at <= $4)
        ORDER BY a.created_at DESC, a.id DESC
        LIMIT $5
        "#,
        filter.entity_type as Option<AuditEntity>,
        filter.entity_id,
        filter.start_date,
        filter.end_date,
        filter.limit,
    )
    .fetch_all(executor)
    .await
}
