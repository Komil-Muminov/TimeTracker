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
          AND ($3::text IS NULL OR e.name ILIKE $3 OR e.position ILIKE $3
               OR e.department ILIKE $3 OR u.login ILIKE $3)
        ORDER BY (e.deactivated_at IS NOT NULL), e.created_at DESC, e.id
        LIMIT $4 OFFSET $5
        "#,
        filter.include_inactive,
        filter.own_id,
        filter.search,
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
          AND ($3::text IS NULL OR e.name ILIKE $3 OR e.position ILIKE $3
               OR e.department ILIKE $3 OR u.login ILIKE $3)
        "#,
        filter.include_inactive,
        filter.own_id,
        filter.search,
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
