use sqlx::PgExecutor;
use uuid::Uuid;

use super::types::{Employee, NewEmployee};

pub async fn insert(executor: impl PgExecutor<'_>, new: &NewEmployee) -> sqlx::Result<Employee> {
    sqlx::query_as!(
        Employee,
        r#"
        INSERT INTO employees (name, position, department)
        VALUES ($1, $2, $3)
        RETURNING id, name, position, department, NULL::text AS "login?", created_at
        "#,
        new.name,
        new.position,
        new.department,
    )
    .fetch_one(executor)
    .await
}

pub async fn update(executor: impl PgExecutor<'_>, id: Uuid, changes: &NewEmployee) -> sqlx::Result<Option<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        UPDATE employees
        SET name = $2, position = $3, department = $4
        WHERE id = $1
        RETURNING id, name, position, department, NULL::text AS "login?", created_at
        "#,
        id,
        changes.name,
        changes.position,
        changes.department,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_all(executor: impl PgExecutor<'_>) -> sqlx::Result<Vec<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT e.id, e.name, e.position, e.department, u.login AS "login?", e.created_at
        FROM employees e
        LEFT JOIN users u ON u.employee_id = e.id
        ORDER BY e.created_at DESC
        "#,
    )
    .fetch_all(executor)
    .await
}

pub async fn find_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT e.id, e.name, e.position, e.department, u.login AS "login?", e.created_at
        FROM employees e
        LEFT JOIN users u ON u.employee_id = e.id
        WHERE e.id = $1
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!("DELETE FROM employees WHERE id = $1", id)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() > 0)
}
