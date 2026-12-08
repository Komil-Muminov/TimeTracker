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
          AND ($5::audit_action IS NULL OR a.action = $5)
          AND ($6::text IS NULL OR a.actor_login ILIKE $6)
        ORDER BY
          CASE WHEN $7 = 'asc' THEN a.created_at END ASC,
          CASE WHEN $7 = 'desc' THEN a.created_at END DESC,
          a.id DESC
        LIMIT $8 OFFSET $9
        "#,
        filter.entity_type as Option<AuditEntity>,
        filter.entity_id,
        filter.start_date,
        filter.end_date,
        filter.action as Option<AuditAction>,
        filter.actor_login,
        filter.sorting.order_name(),
        filter.pagination.limit(),
        filter.pagination.offset(),
    )
    .fetch_all(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, filter: &AuditFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "total!"
        FROM audit_log a
        WHERE ($1::audit_entity IS NULL OR a.entity_type = $1)
          AND ($2::uuid IS NULL OR a.entity_id = $2)
          AND ($3::timestamptz IS NULL OR a.created_at >= $3)
          AND ($4::timestamptz IS NULL OR a.created_at <= $4)
          AND ($5::audit_action IS NULL OR a.action = $5)
          AND ($6::text IS NULL OR a.actor_login ILIKE $6)
        "#,
        filter.entity_type as Option<AuditEntity>,
        filter.entity_id,
        filter.start_date,
        filter.end_date,
        filter.action as Option<AuditAction>,
        filter.actor_login,
    )
    .fetch_one(executor)
    .await
}
