mod common;

use axum::http::StatusCode;
use common::TestApp;
use common::time::Clock;
use serde_json::{Value, json};
use sqlx::PgPool;

fn manual(employee_id: &str, start: String, end: String) -> Value {
    json!({ "employeeId": employee_id, "taskDescription": "Ручная запись", "startTime": start, "endTime": end })
}

async fn setup(pool: PgPool) -> (TestApp, String, String) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    (app, admin, id)
}

#[sqlx::test]
async fn manual_entry_is_saved_with_duration(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();

    let response = app.post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(120), clock.ago(30))).await;

    assert_eq!(response.status, StatusCode::CREATED, "{}", response.text);
    assert_eq!(response.json()["durationSeconds"], 90 * 60);
    assert_eq!(response.json()["status"], "completed");
}

#[sqlx::test]
async fn end_before_start_is_rejected(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();

    let response = app.post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(30), clock.ago(60))).await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn future_time_is_rejected(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();

    let response = app.post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(30), clock.ahead(60))).await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.error(), "Нельзя указывать время в будущем");
}

#[sqlx::test]
async fn entry_longer_than_day_is_rejected(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();

    let response = app
        .post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(25 * 60), clock.ago(0)))
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn overlapping_entries_are_conflict_but_adjacent_are_fine(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();
    let uri = "/api/time-entries/manual-create";
    app.post(uri, &admin, manual(&id, clock.ago(180), clock.ago(60))).await;

    let overlap = app.post(uri, &admin, manual(&id, clock.ago(120), clock.ago(30))).await;
    let adjacent = app.post(uri, &admin, manual(&id, clock.ago(60), clock.ago(30))).await;

    assert_eq!(overlap.status, StatusCode::CONFLICT);
    assert_eq!(overlap.error(), "Время пересекается с другой записью этого сотрудника");
    assert_eq!(adjacent.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn entry_cannot_overlap_running_timer(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();
    app.post("/api/time-entries/start", &admin, json!({ "employeeId": id, "taskDescription": "Живой" })).await;
    sqlx::query("UPDATE time_entries SET start_time = now() - interval '1 hour' WHERE status = 'running'")
        .execute(&app.pool)
        .await
        .expect("старт таймера сдвинут");

    let inside = app.post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(30), clock.ago(10))).await;
    let before = app.post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(120), clock.ago(90))).await;

    assert_eq!(inside.status, StatusCode::CONFLICT);
    assert_eq!(before.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn update_into_overlap_is_conflict(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();
    let uri = "/api/time-entries/manual-create";
    app.post(uri, &admin, manual(&id, clock.ago(180), clock.ago(120))).await;
    let second = app.post(uri, &admin, manual(&id, clock.ago(60), clock.ago(30))).await.json();
    let update_uri = format!("/api/time-entries/update/{}", second["id"].as_str().unwrap_or_default());

    let body = json!({ "taskDescription": "Сдвиг", "startTime": clock.ago(150), "endTime": clock.ago(30) });
    let response = app.patch(&update_uri, &admin, body).await;

    assert_eq!(response.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn employee_edits_only_own_entries(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    app.create_employee(&admin, "Анна Смирнова", "anna").await;
    let clock = Clock::now();
    let entry = app
        .post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(60), clock.ago(30)))
        .await
        .json();
    let uri = format!("/api/time-entries/update/{}", entry["id"].as_str().unwrap_or_default());
    let body = json!({ "taskDescription": "Чужая", "startTime": clock.ago(60), "endTime": clock.ago(30) });

    let colleague = app.employee_cookie("anna").await;
    let owner = app.employee_cookie("ivan").await;

    assert_eq!(app.patch(&uri, &colleague, body.clone()).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.patch(&uri, &owner, body).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn employee_search_is_scoped_to_himself(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let colleague_id = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    let clock = Clock::now();
    let uri = "/api/time-entries/manual-create";
    app.post(uri, &admin, manual(&id, clock.ago(60), clock.ago(30))).await;
    app.post(uri, &admin, manual(&colleague_id, clock.ago(60), clock.ago(30))).await;
    let employee = app.employee_cookie("ivan").await;

    let own = app.get("/api/time-entries/search", &employee).await.json()["items"].clone();
    let foreign = app.get(&format!("/api/time-entries/search?employeeId={colleague_id}"), &employee).await;

    assert_eq!(own.as_array().map(Vec::len), Some(1));
    assert_eq!(own[0]["employeeId"], id.as_str());
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn only_admin_deletes_entries(pool: PgPool) {
    let (app, admin, id) = setup(pool).await;
    let clock = Clock::now();
    let entry = app
        .post("/api/time-entries/manual-create", &admin, manual(&id, clock.ago(60), clock.ago(30)))
        .await
        .json();
    let uri = format!("/api/time-entries/delete/{}", entry["id"].as_str().unwrap_or_default());
    let employee = app.employee_cookie("ivan").await;

    assert_eq!(app.delete(&uri, &employee).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.delete(&uri, &admin).await.status, StatusCode::OK);
    assert_eq!(app.delete(&uri, &admin).await.status, StatusCode::NOT_FOUND);
}
