mod common;

use axum::http::StatusCode;
use common::TestApp;
use common::time::Clock;
use serde_json::{Value, json};
use sqlx::PgPool;
use timetracker_server::modules::time_entries::run_auto_stop;

async fn history(app: &TestApp, admin: &str, query: &str) -> Vec<Value> {
    let response = app.get(&format!("/api/audit/search?{query}"), admin).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.text);
    response.json()["items"].as_array().cloned().unwrap_or_default()
}

fn actions(records: &[Value]) -> Vec<&str> {
    records.iter().filter_map(|record| record["action"].as_str()).collect()
}

#[sqlx::test]
async fn employee_lifecycle_is_logged_with_diff(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let body = json!({ "name": "Иван Петров", "position": "Lead", "department": "Разработка", "password": "new-pass-123" });
    app.patch(&format!("/api/employees/update/{id}"), &admin, body).await;
    app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;
    app.patch(&format!("/api/employees/activate/{id}"), &admin, json!({})).await;

    let records = history(&app, &admin, &format!("entityType=employee&entityId={id}")).await;

    assert_eq!(actions(&records), vec!["activate", "deactivate", "update", "create"]);
    assert_eq!(records[2]["changes"]["position"], json!({ "from": "Разработчик", "to": "Lead" }));
    assert_eq!(records[2]["changes"]["password"]["to"], "изменён");
    assert!(records[2]["changes"].get("name").is_none());
    assert_eq!(records[1]["changes"]["isActive"], json!({ "from": true, "to": false }));
    assert_eq!(records[3]["changes"]["login"]["to"], "ivan");
    assert_eq!(records[0]["actorLogin"], "admin");
    assert_eq!(records[0]["entityLabel"], "Иван Петров");
}

#[sqlx::test]
async fn password_hash_never_leaks_into_log(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;

    let raw = app.get("/api/audit/search", &admin).await.text;

    assert!(!raw.contains("argon2"));
    assert!(!raw.contains(common::EMPLOYEE_PASSWORD));
}

#[sqlx::test]
async fn timer_flow_is_logged_with_author(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let employee = app.employee_cookie("ivan").await;
    let started = app.post("/api/time-entries/start", &employee, json!({ "employeeId": id, "taskDescription": "API" })).await.json();
    let entry_id = started["id"].as_str().unwrap_or_default();
    app.patch(&format!("/api/time-entries/update/{entry_id}"), &employee, json!({ "taskDescription": "Ревью" })).await;
    app.patch(&format!("/api/time-entries/stop/{entry_id}"), &employee, json!({})).await;

    let records = history(&app, &admin, &format!("entityId={entry_id}")).await;

    assert_eq!(actions(&records), vec!["stop", "update", "start"]);
    assert!(records.iter().all(|record| record["actorLogin"] == "ivan"));
    assert_eq!(records[1]["changes"]["taskDescription"], json!({ "from": "API", "to": "Ревью" }));
    assert_eq!(records[0]["changes"]["status"], json!({ "from": "running", "to": "completed" }));
    assert_eq!(records[0]["entityLabel"], "Иван Петров — Ревью");
}

#[sqlx::test]
async fn unchanged_update_is_not_logged(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let body = json!({ "name": "Иван Петров", "position": "Разработчик", "department": "Разработка" });
    app.patch(&format!("/api/employees/update/{id}"), &admin, body).await;

    let records = history(&app, &admin, &format!("entityId={id}")).await;

    assert_eq!(actions(&records), vec!["create"]);
}

#[sqlx::test]
async fn deleted_entry_keeps_its_last_state(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let clock = Clock::now();
    let body = json!({ "employeeId": id, "taskDescription": "Ошибка", "startTime": clock.ago(60), "endTime": clock.ago(30) });
    let entry = app.post("/api/time-entries/manual-create", &admin, body).await.json();
    let entry_id = entry["id"].as_str().unwrap_or_default();
    app.delete(&format!("/api/time-entries/delete/{entry_id}"), &admin).await;

    let records = history(&app, &admin, &format!("entityType=time_entry&entityId={entry_id}")).await;

    assert_eq!(actions(&records), vec!["delete", "create"]);
    assert_eq!(records[0]["changes"]["taskDescription"], json!({ "from": "Ошибка", "to": null }));
    assert_eq!(records[0]["changes"]["durationSeconds"]["from"], 1800);
}

#[sqlx::test]
async fn deactivation_logs_stopped_timer_and_auto_stop_is_system(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let other = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    app.post("/api/time-entries/start", &admin, json!({ "employeeId": id, "taskDescription": "Живой" })).await;
    app.post("/api/time-entries/start", &admin, json!({ "employeeId": other, "taskDescription": "Забытый" })).await;
    sqlx::query("UPDATE time_entries SET start_time = now() - interval '20 hours' WHERE employee_id = $1::uuid")
        .bind(&other)
        .execute(&pool)
        .await
        .expect("таймер состарен");

    app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;
    run_auto_stop(&pool, 12).await.expect("автостоп");
    let records = history(&app, &admin, "entityType=time_entry").await;

    let auto = records.iter().find(|record| record["action"] == "auto_stop").cloned().unwrap_or_default();
    assert_eq!(auto["actorLogin"], Value::Null);
    assert_eq!(auto["changes"]["autoStopped"], json!({ "from": false, "to": true }));
    let stop = records.iter().find(|record| record["action"] == "stop").cloned().unwrap_or_default();
    assert_eq!(stop["actorLogin"], "admin");
    assert_eq!(stop["entityLabel"], "Иван Петров — Живой");
}

#[sqlx::test]
async fn log_is_admin_only_and_validates_filters(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    let employee = app.employee_cookie("ivan").await;

    assert_eq!(app.get("/api/audit/search", &employee).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.get("/api/audit/search?pageSize=0", &admin).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(app.get("/api/audit/search?entityType=unknown", &admin).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(app.get("/api/audit/search?entityId=bad", &admin).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(history(&app, &admin, "pageSize=1").await.len(), 1);
    let page = app.get("/api/audit/search?page=2&pageSize=1", &admin).await.json();
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"], json!([]));
}
