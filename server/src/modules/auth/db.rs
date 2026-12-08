use sqlx::PgExecutor;
use uuid::Uuid;

use super::types::{CurrentUser, HashedCredentials, StoredCredentials, UserRole};

pub async fn find_credentials(
    executor: impl PgExecutor<'_>,
    login: &str,
) -> sqlx::Result<Option<StoredCredentials>> {
    sqlx::query_as!(
        StoredCredentials,
        "SELECT id, password_hash FROM users WHERE lower(login) = lower($1)",
        login,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_session_user(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<CurrentUser>> {
    sqlx::query_as!(
        CurrentUser,
        r#"
        SELECT u.id, u.login, u.role AS "role: UserRole", u.employee_id, e.name AS "employee_name?"
        FROM users u
        LEFT JOIN employees e ON e.id = u.employee_id
        WHERE u.id = $1
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    credentials: &HashedCredentials,
    role: UserRole,
    employee_id: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO users (login, password_hash, role, employee_id)
        VALUES ($1, $2, $3, $4)
        "#,
        credentials.login,
        credentials.password_hash,
        role as UserRole,
        employee_id,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn admin_exists(executor: impl PgExecutor<'_>) -> sqlx::Result<bool> {
    sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE role = 'admin') AS "exists!""#)
        .fetch_one(executor)
        .await
}
