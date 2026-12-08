use sqlx::PgExecutor;
use uuid::Uuid;

use super::types::{NewManualEntry, NewTimer, TimeEntry, TimeEntryStatus};
use crate::shared::filter::PeriodFilter;

pub async fn insert_running(executor: impl PgExecutor<'_>, timer: &NewTimer) -> sqlx::Result<TimeEntry> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        WITH inserted AS (
            INSERT INTO time_entries (employee_id, task_description, start_time, status)
            VALUES ($1, $2, now(), 'running')
            RETURNING *
        )
        SELECT i.id AS "id!", i.employee_id AS "employee_id!", e.name AS "employee_name!",
               i.task_description AS "task_description!", i.start_time AS "start_time!",
               i.end_time, i.duration_seconds AS "duration_seconds!",
               i.status AS "status!: TimeEntryStatus", i.created_at AS "created_at!"
        FROM inserted i
        JOIN employees e ON e.id = i.employee_id
        "#,
        timer.employee_id,
        timer.task_description,
    )
    .fetch_one(executor)
    .await
}

pub async fn insert_completed(executor: impl PgExecutor<'_>, entry: &NewManualEntry) -> sqlx::Result<TimeEntry> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        WITH inserted AS (
            INSERT INTO time_entries (employee_id, task_description, start_time, end_time, status)
            VALUES ($1, $2, $3, $4, 'completed')
            RETURNING *
        )
        SELECT i.id AS "id!", i.employee_id AS "employee_id!", e.name AS "employee_name!",
               i.task_description AS "task_description!", i.start_time AS "start_time!",
               i.end_time, i.duration_seconds AS "duration_seconds!",
               i.status AS "status!: TimeEntryStatus", i.created_at AS "created_at!"
        FROM inserted i
        JOIN employees e ON e.id = i.employee_id
        "#,
        entry.employee_id,
        entry.task_description,
        entry.start_time,
        entry.end_time,
    )
    .fetch_one(executor)
    .await
}

pub async fn find_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at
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
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at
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
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE t.status = 'running'
        ORDER BY t.start_time DESC
        "#,
    )
    .fetch_all(executor)
    .await
}

pub async fn search(executor: impl PgExecutor<'_>, filter: &PeriodFilter) -> sqlx::Result<Vec<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        SELECT t.id, t.employee_id, e.name AS employee_name, t.task_description, t.start_time,
               t.end_time, t.duration_seconds, t.status AS "status: TimeEntryStatus", t.created_at
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE ($1::uuid IS NULL OR t.employee_id = $1)
          AND ($2::timestamptz IS NULL OR t.start_time >= $2)
          AND ($3::timestamptz IS NULL OR t.start_time <= $3)
        ORDER BY t.start_time DESC
        "#,
        filter.employee_id,
        filter.start_date,
        filter.end_date,
    )
    .fetch_all(executor)
    .await
}

pub async fn stop(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        WITH updated AS (
            UPDATE time_entries
            SET end_time = greatest(now(), start_time), status = 'completed'
            WHERE id = $1 AND status = 'running'
            RETURNING *
        )
        SELECT u.id AS "id!", u.employee_id AS "employee_id!", e.name AS "employee_name!",
               u.task_description AS "task_description!", u.start_time AS "start_time!",
               u.end_time, u.duration_seconds AS "duration_seconds!",
               u.status AS "status!: TimeEntryStatus", u.created_at AS "created_at!"
        FROM updated u
        JOIN employees e ON e.id = u.employee_id
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!("DELETE FROM time_entries WHERE id = $1", id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() > 0)
}
