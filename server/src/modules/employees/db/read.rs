use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::types::{Employee, EmployeeFilter, EmployeeOption};

pub async fn search(executor: impl PgExecutor<'_>, filter: &EmployeeFilter) -> sqlx::Result<Vec<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT e.id, e.name, e.position, e.department, u.login AS "login?",
               (e.deactivated_at IS NULL) AS "is_active!", e.created_at
        FROM employees e
        LEFT JOIN users u ON u.employee_id = e.id
        WHERE ($1 OR e.deactivated_at IS NULL)
          AND ($2::uuid IS NULL OR e.id = $2)
          AND ($3::text IS NULL OR e.name ILIKE $3)
          AND ($4::text IS NULL OR e.department ILIKE $4)
          AND ($5::text IS NULL OR e.position ILIKE $5)
          AND ($6::text IS NULL OR u.login ILIKE $6)
        ORDER BY
          (e.deactivated_at IS NOT NULL),
          CASE WHEN $7 = 'createdAt' AND $8 = 'asc' THEN e.created_at END ASC,
          CASE WHEN $7 = 'createdAt' AND $8 = 'desc' THEN e.created_at END DESC,
          CASE WHEN $7 = 'name' AND $8 = 'asc' THEN e.name END ASC,
          CASE WHEN $7 = 'name' AND $8 = 'desc' THEN e.name END DESC,
          CASE WHEN $7 = 'department' AND $8 = 'asc' THEN e.department END ASC,
          CASE WHEN $7 = 'department' AND $8 = 'desc' THEN e.department END DESC,
          CASE WHEN $7 = 'position' AND $8 = 'asc' THEN e.position END ASC,
          CASE WHEN $7 = 'position' AND $8 = 'desc' THEN e.position END DESC,
          e.id
        LIMIT $9 OFFSET $10
        "#,
        filter.include_inactive,
        filter.own_id,
        filter.name,
        filter.department,
        filter.position,
        filter.login,
        filter.sorting.key_name(),
        filter.sorting.order_name(),
        filter.pagination.limit(),
        filter.pagination.offset(),
    )
    .fetch_all(executor)
    .await
}

pub async fn count(executor: impl PgExecutor<'_>, filter: &EmployeeFilter) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "total!"
        FROM employees e
        LEFT JOIN users u ON u.employee_id = e.id
        WHERE ($1 OR e.deactivated_at IS NULL)
          AND ($2::uuid IS NULL OR e.id = $2)
          AND ($3::text IS NULL OR e.name ILIKE $3)
          AND ($4::text IS NULL OR e.department ILIKE $4)
          AND ($5::text IS NULL OR e.position ILIKE $5)
          AND ($6::text IS NULL OR u.login ILIKE $6)
        "#,
        filter.include_inactive,
        filter.own_id,
        filter.name,
        filter.department,
        filter.position,
        filter.login,
    )
    .fetch_one(executor)
    .await
}

pub async fn options(
    executor: impl PgExecutor<'_>,
    include_inactive: bool,
    own_id: Option<Uuid>,
) -> sqlx::Result<Vec<EmployeeOption>> {
    sqlx::query_as!(
        EmployeeOption,
        r#"
        SELECT e.id, e.name, e.position, (e.deactivated_at IS NULL) AS "is_active!"
        FROM employees e
        WHERE ($1 OR e.deactivated_at IS NULL) AND ($2::uuid IS NULL OR e.id = $2)
        ORDER BY (e.deactivated_at IS NOT NULL), e.name, e.id
        "#,
        include_inactive,
        own_id,
    )
    .fetch_all(executor)
    .await
}

pub async fn find_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT e.id, e.name, e.position, e.department, u.login AS "login?",
               (e.deactivated_at IS NULL) AS "is_active!", e.created_at
        FROM employees e
        LEFT JOIN users u ON u.employee_id = e.id
        WHERE e.id = $1
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}
