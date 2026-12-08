use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::types::{TimeEntry, TimeEntryStatus};
use crate::shared::filter::PeriodFilter;
use crate::shared::pagination::Pagination;

pub async fn find_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at,
               t.auto_stopped
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE t.id = $1
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_running_by_employee(
    executor: impl PgExecutor<'_>,
    employee_id: Uuid,
) -> sqlx::Result<Option<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at,
               t.auto_stopped
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE t.employee_id = $1 AND t.status = 'running'
        "#,
        employee_id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_all_running(executor: impl PgExecutor<'_>) -> sqlx::Result<Vec<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at,
               t.auto_stopped
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE t.status = 'running'
        ORDER BY t.start_time DESC
        "#,
    )
    .fetch_all(executor)
    .await
}

pub async fn search(
    executor: impl PgExecutor<'_>,
    filter: &PeriodFilter,
    pagination: Option<Pagination>,
) -> sqlx::Result<Vec<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at,
               t.auto_stopped
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE ($1::uuid IS NULL OR t.employee_id = $1)
          AND ($2::timestamptz IS NULL OR t.start_time >= $2)
          AND ($3::timestamptz IS NULL OR t.start_time <= $3)
          AND ($6::text IS NULL OR t.task_description ILIKE $6 OR e.name ILIKE $6)
        ORDER BY t.start_time DESC, t.id DESC
        LIMIT $4 OFFSET $5
        "#,
        filter.employee_id,
        filter.start_date,
        filter.end_date,
        pagination.map(|page| page.limit()),
        pagination.map(|page| page.offset()),
        filter.search,
    )
    .fetch_all(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, filter: &PeriodFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "total!"
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE ($1::uuid IS NULL OR t.employee_id = $1)
          AND ($2::timestamptz IS NULL OR t.start_time >= $2)
          AND ($3::timestamptz IS NULL OR t.start_time <= $3)
          AND ($4::text IS NULL OR t.task_description ILIKE $4 OR e.name ILIKE $4)
        "#,
        filter.employee_id,
        filter.start_date,
        filter.end_date,
        filter.search,
    )
    .fetch_one(executor)
    .await
}
