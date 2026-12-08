use std::net::SocketAddr;

use axum::extract::{ConnectInfo, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::CookieJar;

use super::service;
use super::types::{CredentialsDto, CurrentUser, UpdatePasswordDto};
use crate::error::AppResult;
use crate::shared::auth::cookie::{expired_session_cookie, session_cookie};
use crate::shared::extract::AppJson;
use crate::shared::types::SuccessResponse;
use crate::state::AppState;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
}

pub fn protected_router() -> Router<AppState> {
    Router::new()
        .route("/me", get(current_user))
        .route("/update-password", post(update_password))
}

async fn login(
    State(state): State<AppState>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    jar: CookieJar,
    AppJson(dto): AppJson<CredentialsDto>,
) -> AppResult<(CookieJar, Json<CurrentUser>)> {
    let (user, token) = service::login(&state, address.ip(), dto).await?;
    let cookie = session_cookie(token, state.auth.jwt.ttl(), state.auth.cookie_secure);
    Ok((jar.add(cookie), Json(user)))
}

async fn logout(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, Json<SuccessResponse>) {
    let cookie = expired_session_cookie(state.auth.cookie_secure);
    (jar.add(cookie), Json(SuccessResponse::ok()))
}

async fn current_user(user: CurrentUser) -> Json<CurrentUser> {
    Json(user)
}

async fn update_password(
    State(state): State<AppState>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    user: CurrentUser,
    jar: CookieJar,
    AppJson(dto): AppJson<UpdatePasswordDto>,
) -> AppResult<(CookieJar, Json<SuccessResponse>)> {
    let token = service::update_own_password(&state, address.ip(), &user, dto).await?;
    let cookie = session_cookie(token, state.auth.jwt.ttl(), state.auth.cookie_secure);
    Ok((jar.add(cookie), Json(SuccessResponse::ok())))
}
