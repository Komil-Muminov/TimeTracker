use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::types::{NewManualEntry, NewTimer, TimeEntry, TimeEntryChanges, TimeEntryStatus};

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
               i.status AS "status!: TimeEntryStatus", i.created_at AS "created_at!",
               i.auto_stopped AS "auto_stopped!"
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
               i.status AS "status!: TimeEntryStatus", i.created_at AS "created_at!",
               i.auto_stopped AS "auto_stopped!"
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
               u.status AS "status!: TimeEntryStatus", u.created_at AS "created_at!",
               u.auto_stopped AS "auto_stopped!"
        FROM updated u
        JOIN employees e ON e.id = u.employee_id
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    expected_status: TimeEntryStatus,
    changes: &TimeEntryChanges,
) -> sqlx::Result<Option<TimeEntry>> {
    sqlx::query_as!(
        TimeEntry,
        r#"
        WITH updated AS (
            UPDATE time_entries
            SET task_description = $3,
                start_time = COALESCE($4, start_time),
                end_time = CASE WHEN status = 'completed' THEN COALESCE($5, end_time) ELSE end_time END,
                auto_stopped = CASE WHEN $4::timestamptz IS NULL THEN auto_stopped ELSE false END
            WHERE id = $1 AND status = $2
            RETURNING *
        )
        SELECT u.id AS "id!", u.employee_id AS "employee_id!", e.name AS "employee_name!",
               u.task_description AS "task_description!", u.start_time AS "start_time!",
               u.end_time, u.duration_seconds AS "duration_seconds!",
               u.status AS "status!: TimeEntryStatus", u.created_at AS "created_at!",
               u.auto_stopped AS "auto_stopped!"
        FROM updated u
        JOIN employees e ON e.id = u.employee_id
        "#,
        id,
        expected_status as TimeEntryStatus,
        changes.task_description,
        changes.start_time,
        changes.end_time,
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

pub async fn stop_running_for_employee(executor: impl PgExecutor<'_>, employee_id: Uuid) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        r#"
        UPDATE time_entries
        SET end_time = greatest(now(), start_time), status = 'completed'
        WHERE employee_id = $1 AND status = 'running'
        "#,
        employee_id,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn auto_stop_stale(executor: impl PgExecutor<'_>, max_hours: i32) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        r#"
        UPDATE time_entries
        SET end_time = start_time + make_interval(hours => $1),
            status = 'completed',
            auto_stopped = true
        WHERE status = 'running' AND start_time + make_interval(hours => $1) <= now()
        "#,
        max_hours,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}
