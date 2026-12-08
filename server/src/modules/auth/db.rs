use sqlx::PgExecutor;
use uuid::Uuid;

use super::types::{CurrentUser, EmployeeAccount, HashedCredentials, StoredCredentials, UserRole};

pub async fn find_credentials(
    executor: impl PgExecutor<'_>,
    login: &str,
) -> sqlx::Result<Option<StoredCredentials>> {
    sqlx::query_as!(
        StoredCredentials,
        r#"
        SELECT u.id, u.password_hash
        FROM users u
        LEFT JOIN employees e ON e.id = u.employee_id
        WHERE lower(u.login) = lower($1) AND e.deactivated_at IS NULL
        "#,
        login,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_password_hash(executor: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!("SELECT password_hash FROM users WHERE id = $1", user_id)
        .fetch_optional(executor)
        .await
}

pub async fn find_session_user(executor: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<CurrentUser>> {
    sqlx::query_as!(
        CurrentUser,
        r#"
        SELECT u.id, u.login, u.role AS "role: UserRole", u.employee_id,
               e.name AS "employee_name?", u.session_version
        FROM users u
        LEFT JOIN employees e ON e.id = u.employee_id
        WHERE u.id = $1 AND e.deactivated_at IS NULL
        "#,
        id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_employee_account(
    executor: impl PgExecutor<'_>,
    employee_id: Uuid,
) -> sqlx::Result<Option<EmployeeAccount>> {
    sqlx::query_as!(
        EmployeeAccount,
        "SELECT id, login FROM users WHERE employee_id = $1",
        employee_id,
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

pub async fn update_login(executor: impl PgExecutor<'_>, user_id: Uuid, login: &str) -> sqlx::Result<()> {
    sqlx::query!("UPDATE users SET login = $2 WHERE id = $1", user_id, login)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn update_password(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    password_hash: &str,
) -> sqlx::Result<Option<i32>> {
    sqlx::query_scalar!(
        r#"
        UPDATE users
        SET password_hash = $2, session_version = session_version + 1
        WHERE id = $1
        RETURNING session_version
        "#,
        user_id,
        password_hash,
    )
    .fetch_optional(executor)
    .await
}

pub async fn admin_exists(executor: impl PgExecutor<'_>) -> sqlx::Result<bool> {
    sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users WHERE role = 'admin') AS "exists!""#)
        .fetch_one(executor)
        .await
}
