use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::types::{Employee, NewEmployee};

pub async fn insert(executor: impl PgExecutor<'_>, new: &NewEmployee) -> sqlx::Result<Employee> {
    sqlx::query_as!(
        Employee,
        r#"
        INSERT INTO employees (name, position, department)
        VALUES ($1, $2, $3)
        RETURNING id, name, position, department, NULL::text AS "login?",
                  (deactivated_at IS NULL) AS "is_active!", created_at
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
        RETURNING id, name, position, department, NULL::text AS "login?",
                  (deactivated_at IS NULL) AS "is_active!", created_at
        "#,
        id,
        changes.name,
        changes.position,
        changes.department,
    )
    .fetch_optional(executor)
    .await
}

pub async fn deactivate(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE employees SET deactivated_at = now() WHERE id = $1 AND deactivated_at IS NULL",
        id,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn activate(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE employees SET deactivated_at = NULL WHERE id = $1 AND deactivated_at IS NOT NULL",
        id,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() > 0)
}
