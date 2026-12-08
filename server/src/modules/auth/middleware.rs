use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use axum_extra::extract::CookieJar;

use super::service;
use super::types::{CurrentUser, FORBIDDEN_MESSAGE, UNAUTHORIZED_MESSAGE};
use crate::error::{AppError, AppResult};
use crate::shared::auth::cookie::SESSION_COOKIE;
use crate::state::AppState;

pub async fn auth_middleware(
    State(state): State<AppState>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> AppResult<Response> {
    let (user_id, session_version) = jar
        .get(SESSION_COOKIE)
        .and_then(|cookie| state.auth.jwt.verify(cookie.value()))
        .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))?;

    let user = service::authenticate(&state.db, user_id, session_version).await?;
    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

pub async fn require_admin(user: CurrentUser, request: Request, next: Next) -> AppResult<Response> {
    match user.is_admin() {
        true => Ok(next.run(request).await),
        false => Err(AppError::forbidden(FORBIDDEN_MESSAGE)),
    }
}
