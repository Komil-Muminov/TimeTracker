use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::filter::TimeEntryFilter;
use super::super::types::{TimeEntry, TimeEntryStatus};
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
    filter: &TimeEntryFilter,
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
          AND ($4::time_entry_status IS NULL OR t.status = $4)
          AND ($5::text IS NULL OR t.task_description ILIKE $5)
        ORDER BY
          CASE WHEN $6 = 'startTime' AND $7 = 'asc' THEN t.start_time END ASC,
          CASE WHEN $6 = 'startTime' AND $7 = 'desc' THEN t.start_time END DESC,
          CASE WHEN $6 = 'durationSeconds' AND $7 = 'asc' THEN t.duration_seconds END ASC NULLS LAST,
          CASE WHEN $6 = 'durationSeconds' AND $7 = 'desc' THEN t.duration_seconds END DESC NULLS LAST,
          CASE WHEN $6 = 'employeeName' AND $7 = 'asc' THEN e.name END ASC,
          CASE WHEN $6 = 'employeeName' AND $7 = 'desc' THEN e.name END DESC,
          CASE WHEN $6 = 'taskDescription' AND $7 = 'asc' THEN t.task_description END ASC,
          CASE WHEN $6 = 'taskDescription' AND $7 = 'desc' THEN t.task_description END DESC,
          t.start_time DESC, t.id DESC
        LIMIT $8 OFFSET $9
        "#,
        filter.period.employee_id,
        filter.period.start_date,
        filter.period.end_date,
        filter.status as Option<TimeEntryStatus>,
        filter.task,
        filter.sorting.key_name(),
        filter.sorting.order_name(),
        pagination.map(|page| page.limit()),
        pagination.map(|page| page.offset()),
    )
    .fetch_all(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, filter: &TimeEntryFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "total!"
        FROM time_entries t
        WHERE ($1::uuid IS NULL OR t.employee_id = $1)
          AND ($2::timestamptz IS NULL OR t.start_time >= $2)
          AND ($3::timestamptz IS NULL OR t.start_time <= $3)
          AND ($4::time_entry_status IS NULL OR t.status = $4)
          AND ($5::text IS NULL OR t.task_description ILIKE $5)
        "#,
        filter.period.employee_id,
        filter.period.start_date,
        filter.period.end_date,
        filter.status as Option<TimeEntryStatus>,
        filter.task,
    )
    .fetch_one(executor)
    .await
}
