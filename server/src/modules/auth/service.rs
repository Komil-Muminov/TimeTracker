use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::db;
use super::types::{
    Credentials, CredentialsDto, CurrentUser, HashedCredentials, UNAUTHORIZED_MESSAGE, UserRole,
};
use crate::config::AdminBootstrap;
use crate::error::{AppError, AppResult};
use crate::shared::auth::password;
use crate::state::AppState;

const INVALID_CREDENTIALS_MESSAGE: &str = "Неверный логин или пароль";
const LOGIN_TAKEN_MESSAGE: &str = "Пользователь с таким логином уже существует";

pub async fn login(state: &AppState, dto: CredentialsDto) -> AppResult<(CurrentUser, String)> {
    let credentials = dto
        .validate_for_login()
        .map_err(|_| AppError::unauthorized(INVALID_CREDENTIALS_MESSAGE))?;
    let stored = db::find_credentials(&state.db, &credentials.login).await?;
    let stored_hash = stored.as_ref().map(|record| record.password_hash.clone());

    let user_id = match password::verify(credentials.password, stored_hash).await? {
        true => stored.map(|record| record.id),
        false => None,
    }
    .ok_or_else(|| AppError::unauthorized(INVALID_CREDENTIALS_MESSAGE))?;

    let user = session_user(&state.db, user_id).await?;
    let token = state.auth.jwt.issue(user.id)?;
    Ok((user, token))
}

pub async fn session_user(pool: &PgPool, user_id: Uuid) -> AppResult<CurrentUser> {
    db::find_session_user(pool, user_id)
        .await?
        .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))
}

pub async fn prepare_credentials(dto: CredentialsDto) -> AppResult<HashedCredentials> {
    let Credentials { login, password } = dto.validate_for_create()?;
    Ok(HashedCredentials {
        login,
        password_hash: password::hash(password).await?,
    })
}

pub async fn create_employee_user(
    executor: impl PgExecutor<'_>,
    employee_id: Uuid,
    credentials: &HashedCredentials,
) -> AppResult<()> {
    db::insert(executor, credentials, UserRole::Employee, Some(employee_id))
        .await
        .map_err(map_login_conflict)
}

pub async fn ensure_admin(pool: &PgPool, bootstrap: Option<&AdminBootstrap>) -> AppResult<()> {
    if db::admin_exists(pool).await? {
        return Ok(());
    }
    let Some(bootstrap) = bootstrap else {
        tracing::warn!("администратор не создан: задайте ADMIN_LOGIN и ADMIN_PASSWORD в .env");
        return Ok(());
    };

    let dto = CredentialsDto {
        login: Some(bootstrap.login.clone()),
        password: Some(bootstrap.password.clone()),
    };
    let credentials = prepare_credentials(dto).await?;
    db::insert(pool, &credentials, UserRole::Admin, None)
        .await
        .map_err(map_login_conflict)?;
    tracing::info!(login = %credentials.login, "создан администратор");
    Ok(())
}

fn map_login_conflict(err: sqlx::Error) -> AppError {
    let app_error = AppError::from(err);
    match app_error.is_unique_violation() {
        true => AppError::conflict(LOGIN_TAKEN_MESSAGE),
        false => app_error,
    }
}
