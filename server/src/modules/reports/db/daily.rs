use sqlx::PgExecutor;

use super::super::types::{DailyReportRow, TimelinePoint};
use super::super::filter::{DailySort, ReportFilter};
use crate::shared::sort::Sorting;
use crate::shared::pagination::Pagination;

pub async fn daily(
    executor: impl PgExecutor<'_>,
    filter: &ReportFilter,
    sorting: Sorting<DailySort>,
    pagination: Option<Pagination>,
) -> sqlx::Result<Vec<DailyReportRow>> {
    sqlx::query_as!(
        DailyReportRow,
        r#"
        SELECT e.id AS "employee_id!",
               e.name AS "employee_name!",
               (t.start_time AT TIME ZONE $4)::date AS "day!",
               SUM(t.duration_seconds)::bigint AS "total_duration_seconds!",
               COUNT(*) AS "entries_count!"
        FROM time_entries t
        JOIN employees e ON e.id = t.employee_id
        WHERE t.status = 'completed'
          AND t.start_time >= $1
          AND t.start_time <= $2
          AND ($3::uuid IS NULL OR e.id = $3)
          AND ($5::text IS NULL OR e.department ILIKE $5)
        GROUP BY e.id, 3
        ORDER BY
          CASE WHEN $6 = 'day' AND $7 = 'asc' THEN (t.start_time AT TIME ZONE $4)::date END ASC,
          CASE WHEN $6 = 'day' AND $7 = 'desc' THEN (t.start_time AT TIME ZONE $4)::date END DESC,
          CASE WHEN $6 = 'totalDurationSeconds' AND $7 = 'asc' THEN SUM(t.duration_seconds) END ASC,
          CASE WHEN $6 = 'totalDurationSeconds' AND $7 = 'desc' THEN SUM(t.duration_seconds) END DESC,
          CASE WHEN $6 = 'employeeName' AND $7 = 'asc' THEN e.name END ASC,
          CASE WHEN $6 = 'employeeName' AND $7 = 'desc' THEN e.name END DESC,
          3 DESC, e.name ASC, e.id
        LIMIT $8 OFFSET $9
        "#,
        filter.period.start_date,
        filter.period.end_date,
        filter.period.employee_id,
        filter.period.timezone.name(),
        filter.department,
        sorting.key_name(),
        sorting.order_name(),
        pagination.map(|page| page.limit()),
        pagination.map(|page| page.offset()),
    )
    .fetch_all(executor)
    .await
}

pub async fn daily_count(executor: impl PgExecutor<'_>, filter: &ReportFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "total!"
        FROM (
            SELECT 1
            FROM time_entries t
            JOIN employees e ON e.id = t.employee_id
            WHERE t.status = 'completed'
              AND t.start_time >= $1
              AND t.start_time <= $2
              AND ($3::uuid IS NULL OR e.id = $3)
              AND ($5::text IS NULL OR e.department ILIKE $5)
            GROUP BY e.id, (t.start_time AT TIME ZONE $4)::date
        ) grouped
        "#,
        filter.period.start_date,
        filter.period.end_date,
        filter.period.employee_id,
        filter.period.timezone.name(),
        filter.department,
    )
    .fetch_one(executor)
    .await
}

pub async fn timeline(executor: impl PgExecutor<'_>, filter: &ReportFilter) -> sqlx::Result<Vec<TimelinePoint>> {
    sqlx::query_as!(
        TimelinePoint,
        r#"
        WITH days AS (
            SELECT generate_series(($1::timestamptz AT TIME ZONE $4)::date, ($2::timestamptz AT TIME ZONE $4)::date, interval '1 day')::date AS day
        ),
        entries AS (
            SELECT (t.start_time AT TIME ZONE $4)::date AS day, t.duration_seconds
            FROM time_entries t
            JOIN employees e ON e.id = t.employee_id
            WHERE t.status = 'completed'
              AND t.start_time >= $1
              AND t.start_time <= $2
              AND ($3::uuid IS NULL OR e.id = $3)
              AND ($5::text IS NULL OR e.department ILIKE $5)
        )
        SELECT d.day AS "day!",
               COALESCE(SUM(en.duration_seconds), 0)::bigint AS "total_duration_seconds!",
               COUNT(en.day) AS "entries_count!"
        FROM days d
        LEFT JOIN entries en ON en.day = d.day
        GROUP BY d.day
        ORDER BY d.day
        "#,
        filter.period.start_date,
        filter.period.end_date,
        filter.period.employee_id,
        filter.period.timezone.name(),
        filter.department,
    )
    .fetch_all(executor)
    .await
}
