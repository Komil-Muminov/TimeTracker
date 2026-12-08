use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::db;
use super::types::{
    AccessChanges, Credentials, CredentialsDto, HashedAccessChanges, HashedCredentials, UserRole,
};
use crate::config::AdminBootstrap;
use crate::error::{AppError, AppResult};
use crate::shared::auth::password;

const LOGIN_TAKEN_MESSAGE: &str = "Пользователь с таким логином уже существует";
const ACCESS_REQUIRES_BOTH_MESSAGE: &str = "Чтобы открыть доступ сотруднику, укажите логин и пароль";

pub async fn prepare_credentials(dto: CredentialsDto) -> AppResult<HashedCredentials> {
    let Credentials { login, password } = dto.validate_for_create()?;
    Ok(HashedCredentials {
        login,
        password_hash: password::hash(password).await?,
    })
}

pub async fn prepare_access_changes(dto: CredentialsDto) -> AppResult<HashedAccessChanges> {
    let AccessChanges { login, password } = dto.validate_for_update()?;
    let password_hash = match password {
        Some(raw) => Some(password::hash(raw).await?),
        None => None,
    };
    Ok(HashedAccessChanges { login, password_hash })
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

pub async fn apply_employee_access(
    conn: &mut PgConnection,
    employee_id: Uuid,
    changes: HashedAccessChanges,
) -> AppResult<Option<String>> {
    let account = db::find_employee_account(&mut *conn, employee_id).await?;

    match (account, changes.login, changes.password_hash) {
        (Some(account), login, password_hash) => {
            if let Some(login) = &login {
                db::update_login(&mut *conn, account.id, login)
                    .await
                    .map_err(map_login_conflict)?;
            }
            if let Some(password_hash) = &password_hash {
                db::update_password(&mut *conn, account.id, password_hash).await?;
            }
            Ok(Some(login.unwrap_or(account.login)))
        }
        (None, None, None) => Ok(None),
        (None, Some(login), Some(password_hash)) => {
            let credentials = HashedCredentials { login, password_hash };
            create_employee_user(&mut *conn, employee_id, &credentials).await?;
            Ok(Some(credentials.login))
        }
        (None, _, _) => Err(AppError::validation(ACCESS_REQUIRES_BOTH_MESSAGE)),
    }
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
