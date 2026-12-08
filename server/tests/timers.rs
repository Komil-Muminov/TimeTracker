mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;
use sqlx::PgPool;
use tokio::task::JoinSet;
use timetracker_server::modules::time_entries::run_auto_stop;

const MAX_TIMER_HOURS: i32 = 12;

fn start_body(employee_id: &str) -> serde_json::Value {
    json!({ "employeeId": employee_id, "taskDescription": "Разработка API" })
}

#[sqlx::test]
async fn start_and_stop_timer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;

    let started = app.post("/api/time-entries/start", &admin, start_body(&id)).await;
    let entry_id = started.json()["id"].as_str().unwrap_or_default().to_owned();
    let active = app.get("/api/time-entries/active", &admin).await.json();
    let stopped = app.patch(&format!("/api/time-entries/stop/{entry_id}"), &admin, json!({})).await;

    assert_eq!(started.status, StatusCode::CREATED);
    assert_eq!(started.json()["status"], "running");
    assert_eq!(active.as_array().map(Vec::len), Some(1));
    assert_eq!(stopped.status, StatusCode::OK);
    assert_eq!(stopped.json()["status"], "completed");
    assert_eq!(stopped.json()["autoStopped"], false);
}

#[sqlx::test]
async fn second_timer_is_conflict(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    app.post("/api/time-entries/start", &admin, start_body(&id)).await;

    let second = app.post("/api/time-entries/start", &admin, start_body(&id)).await;

    assert_eq!(second.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn concurrent_starts_create_single_timer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let body = start_body(&id);

    let mut attempts = JoinSet::new();
    for _ in 0..8 {
        let (app, admin, body) = (app.clone(), admin.clone(), body.clone());
        attempts.spawn(async move { app.post("/api/time-entries/start", &admin, body).await.status });
    }
    let statuses = attempts.join_all().await;

    assert_eq!(statuses.iter().filter(|status| **status == StatusCode::CREATED).count(), 1);
    assert_eq!(statuses.iter().filter(|status| **status == StatusCode::CONFLICT).count(), 7);
}

#[sqlx::test]
async fn stopping_twice_is_conflict(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let started = app.post("/api/time-entries/start", &admin, start_body(&id)).await.json();
    let uri = format!("/api/time-entries/stop/{}", started["id"].as_str().unwrap_or_default());

    app.patch(&uri, &admin, json!({})).await;
    let repeated = app.patch(&uri, &admin, json!({})).await;

    assert_eq!(repeated.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn employee_cannot_start_timer_for_colleague(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    let colleague = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    let employee = app.employee_cookie("ivan").await;

    let response = app.post("/api/time-entries/start", &employee, start_body(&colleague)).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn inactive_employee_cannot_start_timer(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;

    let response = app.post("/api/time-entries/start", &admin, start_body(&id)).await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.error(), "Сотрудник деактивирован");
}

#[sqlx::test]
async fn running_timer_allows_only_task_change(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let started = app.post("/api/time-entries/start", &admin, start_body(&id)).await.json();
    let uri = format!("/api/time-entries/update/{}", started["id"].as_str().unwrap_or_default());

    let renamed = app.patch(&uri, &admin, json!({ "taskDescription": "Ревью" })).await;
    let moved = app
        .patch(&uri, &admin, json!({ "taskDescription": "Ревью", "startTime": started["startTime"] }))
        .await;

    assert_eq!(renamed.json()["taskDescription"], "Ревью");
    assert_eq!(moved.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn stale_timers_are_auto_stopped_at_limit(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let fresh = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    app.post("/api/time-entries/start", &admin, start_body(&fresh)).await;
    sqlx::query(
        "INSERT INTO time_entries (employee_id, task_description, start_time, status)
         VALUES ($1::uuid, 'Забытый', now() - interval '20 hours', 'running')",
    )
    .bind(&id)
    .execute(&pool)
    .await
    .expect("забытый таймер вставлен");

    let stopped = run_auto_stop(&pool, MAX_TIMER_HOURS).await.expect("автостоп выполнен");
    let entries = app.get(&format!("/api/time-entries/search?employeeId={id}"), &admin).await.json()["items"].clone();

    assert_eq!(stopped, 1);
    assert_eq!(entries[0]["autoStopped"], true);
    assert_eq!(entries[0]["durationSeconds"], 12 * 3600);
    assert_eq!(app.get("/api/time-entries/active", &admin).await.json().as_array().map(Vec::len), Some(1));
}
