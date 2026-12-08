use sqlx::PgExecutor;

use super::types::EmployeeReportSummary;
use crate::shared::filter::PeriodFilter;

pub async fn summary(
    executor: impl PgExecutor<'_>,
    filter: &PeriodFilter,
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
               ) AS "has_active_timer!"
        FROM employees e
        LEFT JOIN completed c ON c.employee_id = e.id
        WHERE ($3::uuid IS NULL OR e.id = $3)
        GROUP BY e.id
        ORDER BY 5 DESC, e.name ASC
        "#,
        filter.start_date,
        filter.end_date,
        filter.employee_id,
    )
    .fetch_all(executor)
    .await
}
