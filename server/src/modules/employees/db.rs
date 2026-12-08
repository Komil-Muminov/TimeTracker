use sqlx::PgExecutor;
use uuid::Uuid;

use super::types::{Employee, NewEmployee};

pub async fn insert(executor: impl PgExecutor<'_>, new: &NewEmployee) -> sqlx::Result<Employee> {
    sqlx::query_as!(
        Employee,
        r#"
        INSERT INTO employees (name, position, department)
        VALUES ($1, $2, $3)
        RETURNING id, name, position, department, created_at
        "#,
        new.name,
        new.position,
        new.department,
    )
    .fetch_one(executor)
    .await
}

pub async fn find_all(executor: impl PgExecutor<'_>) -> sqlx::Result<Vec<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT id, name, position, department, created_at
        FROM employees
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(executor)
    .await
}

pub async fn find_by_id(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Employee>> {
    sqlx::query_as!(
        Employee,
        r#"
        SELECT id, name, position, department, created_at
        FROM employees
        WHERE id = $1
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
