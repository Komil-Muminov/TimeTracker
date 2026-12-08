use std::net::IpAddr;

use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{CredentialsDto, CurrentUser, UNAUTHORIZED_MESSAGE, UpdatePasswordDto};
use crate::error::{AppError, AppResult};
use crate::shared::auth::password;
use crate::state::AppState;

const INVALID_CREDENTIALS_MESSAGE: &str = "Неверный логин или пароль";
const WRONG_CURRENT_PASSWORD_MESSAGE: &str = "Текущий пароль указан неверно";
const SAME_PASSWORD_MESSAGE: &str = "Новый пароль должен отличаться от текущего";

pub async fn login(state: &AppState, ip: IpAddr, dto: CredentialsDto) -> AppResult<(CurrentUser, String)> {
    let throttle = &state.auth.login_throttle;
    let credentials = dto
        .validate_for_login()
        .map_err(|_| AppError::unauthorized(INVALID_CREDENTIALS_MESSAGE))?;
    throttle.ensure_allowed(ip, &credentials.login)?;

    let stored = db::find_credentials(&state.db, &credentials.login).await?;
    let stored_hash = stored.as_ref().map(|record| record.password_hash.clone());
    let is_valid = password::verify(credentials.password, stored_hash).await?;

    let Some(user_id) = stored.filter(|_| is_valid).map(|record| record.id) else {
        throttle.register_failure(ip, &credentials.login);
        return Err(AppError::unauthorized(INVALID_CREDENTIALS_MESSAGE));
    };
    throttle.reset(ip, &credentials.login);

    let user = find_user(&state.db, user_id).await?;
    let token = state.auth.jwt.issue(user.id, user.session_version)?;
    Ok((user, token))
}

pub async fn authenticate(pool: &PgPool, user_id: Uuid, session_version: i32) -> AppResult<CurrentUser> {
    let user = find_user(pool, user_id).await?;
    match user.session_version == session_version {
        true => Ok(user),
        false => Err(AppError::unauthorized(UNAUTHORIZED_MESSAGE)),
    }
}

pub async fn update_own_password(
    state: &AppState,
    ip: IpAddr,
    user: &CurrentUser,
    dto: UpdatePasswordDto,
) -> AppResult<String> {
    let change = dto.validate()?;
    let throttle = &state.auth.login_throttle;
    throttle.ensure_allowed(ip, &user.login)?;

    let stored_hash = db::find_password_hash(&state.db, user.id).await?;
    if !password::verify(change.current_password.clone(), stored_hash).await? {
        throttle.register_failure(ip, &user.login);
        return Err(AppError::validation(WRONG_CURRENT_PASSWORD_MESSAGE));
    }
    throttle.reset(ip, &user.login);

    if change.current_password == change.new_password {
        return Err(AppError::validation(SAME_PASSWORD_MESSAGE));
    }

    let password_hash = password::hash(change.new_password).await?;
    let session_version = db::update_password(&state.db, user.id, &password_hash)
        .await?
        .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))?;
    state.auth.jwt.issue(user.id, session_version)
}

async fn find_user(pool: &PgPool, user_id: Uuid) -> AppResult<CurrentUser> {
    db::find_session_user(pool, user_id)
        .await?
        .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))
}
