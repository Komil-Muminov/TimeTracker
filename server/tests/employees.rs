mod common;

use axum::http::StatusCode;
use common::{EMPLOYEE_PASSWORD, TestApp};
use serde_json::{Value, json};
use sqlx::PgPool;

fn names(response: &Value) -> Vec<String> {
    response["items"]
        .as_array()
        .map(|items| items.iter().filter_map(|item| item["name"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

#[sqlx::test]
async fn admin_creates_employee_with_login(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;

    let list = app.get("/api/employees/search", &admin).await.json()["items"].clone();

    assert_eq!(list[0]["name"], "Иван Петров");
    assert_eq!(list[0]["login"], "ivan");
    assert_eq!(list[0]["isActive"], true);
    assert_eq!(app.login("ivan", EMPLOYEE_PASSWORD).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn create_validates_input(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let empty = app.post("/api/employees/create", &admin, json!({})).await;
    let short_password = json!({
        "name": "Иван", "position": "Dev", "department": "IT", "login": "ivan", "password": "123"
    });
    let weak = app.post("/api/employees/create", &admin, short_password).await;

    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    assert_eq!(weak.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn duplicate_login_is_conflict_case_insensitive(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    let body = json!({
        "name": "Другой Иван", "position": "Dev", "department": "IT",
        "login": "IVAN", "password": EMPLOYEE_PASSWORD
    });

    let response = app.post("/api/employees/create", &admin, body).await;

    assert_eq!(response.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn update_changes_fields_and_resets_password(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let body = json!({
        "name": "Иван Сидоров", "position": "Lead", "department": "QA", "password": "reset-pass-123"
    });

    let response = app.patch(&format!("/api/employees/update/{id}"), &admin, body).await;

    assert_eq!(response.status, StatusCode::OK, "{}", response.text);
    assert_eq!(response.json()["name"], "Иван Сидоров");
    assert_eq!(app.login("ivan", EMPLOYEE_PASSWORD).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.login("ivan", "reset-pass-123").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn update_unknown_employee_is_not_found(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let uri = "/api/employees/update/00000000-0000-0000-0000-000000000000";
    let body = json!({ "name": "Кто-то", "position": "Dev", "department": "IT" });

    assert_eq!(app.patch(uri, &admin, body).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn invalid_uuid_in_path_is_bad_request(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let response = app.patch("/api/employees/deactivate/not-a-uuid", &admin, json!({})).await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn deactivation_blocks_login_stops_timer_and_keeps_history(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let session = app.employee_cookie("ivan").await;
    let start = json!({ "employeeId": id, "taskDescription": "Задача" });
    assert_eq!(app.post("/api/time-entries/start", &admin, start).await.status, StatusCode::CREATED);

    let response = app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["isActive"], false);
    assert_eq!(app.get("/api/auth/me", &session).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.login("ivan", EMPLOYEE_PASSWORD).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.get("/api/time-entries/active", &admin).await.json(), json!([]));
    let history = app.get(&format!("/api/time-entries/search?employeeId={id}"), &admin).await.json()["items"].clone();
    assert_eq!(history[0]["status"], "completed");
}

#[sqlx::test]
async fn repeated_deactivation_is_conflict(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let uri = format!("/api/employees/deactivate/{id}");

    app.patch(&uri, &admin, json!({})).await;
    let repeated = app.patch(&uri, &admin, json!({})).await;

    assert_eq!(repeated.status, StatusCode::CONFLICT);
    assert_eq!(repeated.error(), "Сотрудник уже деактивирован");
}

#[sqlx::test]
async fn search_hides_inactive_unless_requested(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    app.create_employee(&admin, "Анна Смирнова", "anna").await;
    app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;

    let active = app.get("/api/employees/search", &admin).await.json();
    let all = app.get("/api/employees/search?includeInactive=true", &admin).await.json();

    assert_eq!(names(&active), vec!["Анна Смирнова"]);
    assert_eq!(names(&all), vec!["Анна Смирнова", "Иван Петров"]);
}

#[sqlx::test]
async fn activation_restores_access(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    app.patch(&format!("/api/employees/deactivate/{id}"), &admin, json!({})).await;

    let response = app.patch(&format!("/api/employees/activate/{id}"), &admin, json!({})).await;
    let repeated = app.patch(&format!("/api/employees/activate/{id}"), &admin, json!({})).await;

    assert_eq!(response.json()["isActive"], true);
    assert_eq!(repeated.status, StatusCode::CONFLICT);
    assert_eq!(app.login("ivan", EMPLOYEE_PASSWORD).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn employee_sees_only_himself(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    app.create_employee(&admin, "Иван Петров", "ivan").await;
    app.create_employee(&admin, "Анна Смирнова", "anna").await;
    let employee = app.employee_cookie("ivan").await;

    let list = app.get("/api/employees/search", &employee).await.json();

    assert_eq!(names(&list), vec!["Иван Петров"]);
}
