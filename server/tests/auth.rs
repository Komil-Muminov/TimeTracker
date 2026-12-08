mod common;

use axum::http::{Method, StatusCode};
use common::{ADMIN_LOGIN, ADMIN_PASSWORD, EMPLOYEE_PASSWORD, TestApp};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn login_sets_http_only_cookie_and_returns_user(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let response = app.login(ADMIN_LOGIN, ADMIN_PASSWORD).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["role"], "admin");
    let raw_cookie = response.headers["set-cookie"].to_str().unwrap_or_default();
    assert!(raw_cookie.contains("HttpOnly"));
    assert!(raw_cookie.contains("SameSite=Strict"));
    assert!(!response.text.contains("token"));
}

#[sqlx::test]
async fn wrong_password_is_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let response = app.login(ADMIN_LOGIN, "wrong-password").await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.error(), "Неверный логин или пароль");
    assert!(response.session_cookie().is_none());
}

#[sqlx::test]
async fn empty_credentials_get_generic_error(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let response = app.request(Method::POST, "/api/auth/login", None, Some(json!({}))).await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(response.error(), "Неверный логин или пароль");
}

#[sqlx::test]
async fn protected_routes_require_session(pool: PgPool) {
    let app = TestApp::new(pool).await;

    for uri in ["/api/auth/me", "/api/employees/search", "/api/time-entries/search", "/api/reports/summary"] {
        let response = app.request(Method::GET, uri, None, None).await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[sqlx::test]
async fn forged_cookie_is_rejected(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let response = app.get("/api/auth/me", "tt_session=forged.token.value").await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn me_returns_current_user(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let response = app.get("/api/auth/me", &admin).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["login"], ADMIN_LOGIN);
}

#[sqlx::test]
async fn employee_cannot_use_admin_routes(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    let employee = app.employee_cookie("ivan").await;

    let summary = app.get("/api/reports/summary", &employee).await;
    let create = app.post("/api/employees/create", &employee, json!({ "name": "X" })).await;

    assert_eq!(summary.status, StatusCode::FORBIDDEN);
    assert_eq!(create.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn login_is_throttled_after_repeated_failures(pool: PgPool) {
    let app = TestApp::new(pool).await;

    for _ in 0..5 {
        let response = app.login(ADMIN_LOGIN, "wrong-password").await;
        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
    let blocked = app.login(ADMIN_LOGIN, ADMIN_PASSWORD).await;

    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
async fn logout_expires_cookie(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let response = app.request(Method::POST, "/api/auth/logout", None, None).await;

    assert_eq!(response.status, StatusCode::OK);
    let raw_cookie = response.headers["set-cookie"].to_str().unwrap_or_default();
    assert!(raw_cookie.contains("Max-Age=0"));
}

#[sqlx::test]
async fn password_change_invalidates_other_sessions(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    let first = app.employee_cookie("ivan").await;
    let second = app.employee_cookie("ivan").await;

    let body = json!({ "currentPassword": EMPLOYEE_PASSWORD, "newPassword": "brand-new-pass-1" });
    let response = app.post("/api/auth/update-password", &first, body).await;
    let renewed = response.session_cookie().unwrap_or_default();

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(app.get("/api/auth/me", &second).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.get("/api/auth/me", &renewed).await.status, StatusCode::OK);
    assert_eq!(app.login("ivan", "brand-new-pass-1").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn password_change_requires_correct_current_password(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let body = json!({ "currentPassword": "not-my-password", "newPassword": "brand-new-pass-1" });
    let response = app.post("/api/auth/update-password", &admin, body).await;

    assert!(response.status.is_client_error());
    assert_eq!(app.login(ADMIN_LOGIN, ADMIN_PASSWORD).await.status, StatusCode::OK);
}
