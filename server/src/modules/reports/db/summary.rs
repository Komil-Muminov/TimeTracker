use sqlx::PgExecutor;

use super::super::types::{EmployeeReportSummary, ReportTotals};
use super::super::filter::{ReportFilter, SummarySort};
use crate::shared::sort::Sorting;
use crate::shared::pagination::Pagination;

pub async fn summary(
    executor: impl PgExecutor<'_>,
    filter: &ReportFilter,
    sorting: Sorting<SummarySort>,
    pagination: Option<Pagination>,
) -> sqlx::Result<Vec<EmployeeReportSummary>> {
    sqlx::query_as!(
        EmployeeReportSummary,
        r#"
        WITH completed AS (
            SELECT t.employee_id, t.duration_seconds
            FROM time_entries t
            WHERE t.status = 'completed'
              AND ($1::timestamptz IS NULL OR t.start_time >= $1)
              AND ($2::timestamptz IS NULL OR t.start_time <= $2)
        )
        SELECT e.id AS "employee_id!",
               e.name AS "employee_name!",
               e.position AS "position!",
               e.department AS "department!",
               COALESCE(SUM(c.duration_seconds), 0)::bigint AS "total_duration_seconds!",
               COUNT(c.employee_id) AS "completed_tasks_count!",
               EXISTS (
                   SELECT 1 FROM time_entries r
                   WHERE r.employee_id = e.id AND r.status = 'running'
               ) AS "has_active_timer!",
               (e.deactivated_at IS NULL) AS "is_active!"
        FROM employees e
        LEFT JOIN completed c ON c.employee_id = e.id
        WHERE ($3::uuid IS NULL OR e.id = $3)
          AND ($4::text IS NULL OR e.department ILIKE $4)
        GROUP BY e.id
        HAVING e.deactivated_at IS NULL OR COUNT(c.employee_id) > 0
        ORDER BY
          CASE WHEN $5 = 'totalDurationSeconds' AND $6 = 'asc' THEN COALESCE(SUM(c.duration_seconds), 0) END ASC,
          CASE WHEN $5 = 'totalDurationSeconds' AND $6 = 'desc' THEN COALESCE(SUM(c.duration_seconds), 0) END DESC,
          CASE WHEN $5 = 'completedTasksCount' AND $6 = 'asc' THEN COUNT(c.employee_id) END ASC,
          CASE WHEN $5 = 'completedTasksCount' AND $6 = 'desc' THEN COUNT(c.employee_id) END DESC,
          CASE WHEN $5 = 'employeeName' AND $6 = 'asc' THEN e.name END ASC,
          CASE WHEN $5 = 'employeeName' AND $6 = 'desc' THEN e.name END DESC,
          e.name ASC, e.id
        LIMIT $7 OFFSET $8
        "#,
        filter.period.start_date,
        filter.period.end_date,
        filter.period.employee_id,
        filter.department,
        sorting.key_name(),
        sorting.order_name(),
        pagination.map(|page| page.limit()),
        pagination.map(|page| page.offset()),
    )
    .fetch_all(executor)
    .await
}

pub async fn totals(executor: impl PgExecutor<'_>, filter: &ReportFilter) -> sqlx::Result<ReportTotals> {
    sqlx::query_as!(
        ReportTotals,
        r#"
        WITH completed AS (
            SELECT t.employee_id, t.duration_seconds
            FROM time_entries t
            WHERE t.status = 'completed'
              AND ($1::timestamptz IS NULL OR t.start_time >= $1)
              AND ($2::timestamptz IS NULL OR t.start_time <= $2)
        ),
        grouped AS (
            SELECT COALESCE(SUM(c.duration_seconds), 0)::bigint AS seconds,
                   COUNT(c.employee_id) AS tasks,
                   EXISTS (
                       SELECT 1 FROM time_entries r
                       WHERE r.employee_id = e.id AND r.status = 'running'
                   ) AS has_active
            FROM employees e
            LEFT JOIN completed c ON c.employee_id = e.id
            WHERE ($3::uuid IS NULL OR e.id = $3)
              AND ($4::text IS NULL OR e.department ILIKE $4)
            GROUP BY e.id
            HAVING e.deactivated_at IS NULL OR COUNT(c.employee_id) > 0
        )
        SELECT COUNT(*) AS "employees_count!",
               COALESCE(SUM(seconds), 0)::bigint AS "total_seconds!",
               COALESCE(SUM(tasks), 0)::bigint AS "total_tasks!",
               COUNT(*) FILTER (WHERE has_active) AS "active_count!",
               COALESCE(MAX(seconds), 0)::bigint AS "max_duration_seconds!"
        FROM grouped
        "#,
        filter.period.start_date,
        filter.period.end_date,
        filter.period.employee_id,
        filter.department,
    )
    .fetch_one(executor)
    .await
}
