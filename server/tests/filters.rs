mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::{Value, json};
use sqlx::PgPool;

const PERIOD: &str = "startDate=2026-11-01T00:00:00Z&endDate=2026-11-30T23:59:59Z";

fn field(page: &Value, key: &str) -> Vec<String> {
    page["items"].as_array().into_iter().flatten().filter_map(|item| item[key].as_str().map(str::to_owned)).collect()
}

async fn seeded(pool: PgPool) -> (TestApp, String, String) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let ivan = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let anna = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    for (id, task, start, end) in [
        (&ivan, "Разработка API", "2026-11-10T06:00:00Z", "2026-11-10T08:00:00Z"),
        (&ivan, "Ревью 100%_кода", "2026-11-11T06:00:00Z", "2026-11-11T07:00:00Z"),
        (&anna, "Дизайн макетов", "2026-11-12T09:00:00Z", "2026-11-12T09:30:00Z"),
    ] {
        let body = json!({ "employeeId": id, "taskDescription": task, "startTime": start, "endTime": end });
        assert_eq!(app.post("/api/time-entries/manual-create", &admin, body).await.status, StatusCode::CREATED);
    }
    (app, admin, ivan)
}

#[sqlx::test]
async fn entries_filter_by_task_and_status_keys(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let by_task = app.get("/api/time-entries/search?task=api", &admin).await.json();
    let by_status = app.get("/api/time-entries/search?status=completed", &admin).await.json();
    let bad_status = app.get("/api/time-entries/search?status=paused", &admin).await;
    let no_universal = app.get("/api/time-entries/search?q=смирнова", &admin).await.json();

    assert_eq!(field(&by_task, "taskDescription"), vec!["Разработка API"]);
    assert_eq!(by_task["total"], 1);
    assert_eq!(by_status["total"], 3);
    assert_eq!(bad_status.status, StatusCode::BAD_REQUEST);
    assert_eq!(no_universal["total"], 3);
}

#[sqlx::test]
async fn task_key_does_not_search_employee_name(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let page = app.get("/api/time-entries/search?task=смирнова", &admin).await.json();

    assert_eq!(page["total"], 0);
}

#[sqlx::test]
async fn like_wildcards_are_searched_literally(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let percent = app.get("/api/time-entries/search?task=100%25_", &admin).await.json();
    let underscore = app.get("/api/time-entries/search?task=_", &admin).await.json();

    assert_eq!(field(&percent, "taskDescription"), vec!["Ревью 100%_кода"]);
    assert_eq!(underscore["total"], 1);
}

#[sqlx::test]
async fn entries_sort_by_whitelisted_keys(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let by_duration = app.get("/api/time-entries/search?sortBy=durationSeconds&sortOrder=asc", &admin).await.json();
    let by_name = app.get("/api/time-entries/search?sortBy=employeeName&sortOrder=asc", &admin).await.json();
    let unknown = app.get("/api/time-entries/search?sortBy=password", &admin).await;
    let bad_order = app.get("/api/time-entries/search?sortOrder=up", &admin).await;

    assert_eq!(field(&by_duration, "taskDescription"), vec!["Дизайн макетов", "Ревью 100%_кода", "Разработка API"]);
    assert_eq!(field(&by_name, "employeeName")[0], "Анна Смирнова");
    assert_eq!(unknown.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_order.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn export_respects_keys(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let csv = app.get("/api/time-entries/export?task=дизайн", &admin).await.text;

    assert!(csv.contains("Дизайн макетов"));
    assert!(!csv.contains("Разработка API"));
}

#[sqlx::test]
async fn employees_filter_by_separate_keys(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let by_login = app.get("/api/employees/search?login=ANNA", &admin).await.json();
    let by_name = app.get("/api/employees/search?name=петров", &admin).await.json();
    let name_is_not_login = app.get("/api/employees/search?name=anna", &admin).await.json();
    let sorted = app.get("/api/employees/search?sortBy=name&sortOrder=asc", &admin).await.json();
    let first = app.get("/api/employees/search?pageSize=1", &admin).await.json();
    let bad_flag = app.get("/api/employees/search?includeInactive=yes", &admin).await;

    assert_eq!(field(&by_login, "name"), vec!["Анна Смирнова"]);
    assert_eq!(field(&by_name, "name"), vec!["Иван Петров"]);
    assert_eq!(name_is_not_login["total"], 0);
    assert_eq!(field(&sorted, "name"), vec!["Анна Смирнова", "Иван Петров"]);
    assert_eq!(first["total"], 2);
    assert_eq!(field(&first, "name").len(), 1);
    assert_eq!(bad_flag.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn employee_options_list_everyone_for_selects(pool: PgPool) {
    let (app, admin, ivan) = seeded(pool).await;
    app.patch(&format!("/api/employees/deactivate/{ivan}"), &admin, json!({})).await;
    let employee = app.employee_cookie("anna").await;

    let active = app.get("/api/employees/options", &admin).await.json();
    let all = app.get("/api/employees/options?includeInactive=true", &admin).await.json();
    let own = app.get("/api/employees/options", &employee).await.json();

    assert_eq!(active, json!([{ "id": active[0]["id"], "name": "Анна Смирнова", "position": "Разработчик", "isActive": true }]));
    assert_eq!(all.as_array().map(Vec::len), Some(2));
    assert_eq!(own.as_array().map(Vec::len), Some(1));
}

#[sqlx::test]
async fn reports_filter_by_department_sort_and_page(pool: PgPool) {
    let (app, admin, ivan) = seeded(pool).await;
    let body = json!({ "name": "Иван Петров", "position": "Дизайнер", "department": "Дизайн" });
    assert_eq!(app.patch(&format!("/api/employees/update/{ivan}"), &admin, body).await.status, StatusCode::OK);

    let page = app.get(&format!("/api/reports/summary?{PERIOD}&pageSize=1&page=2"), &admin).await.json();
    let found = app.get(&format!("/api/reports/summary?{PERIOD}&department=дизайн"), &admin).await.json();
    let by_name = app.get(&format!("/api/reports/summary?{PERIOD}&sortBy=employeeName&sortOrder=asc"), &admin).await.json();
    let daily = app.get(&format!("/api/reports/daily?{PERIOD}&pageSize=2"), &admin).await.json();
    let daily_asc = app.get(&format!("/api/reports/daily?{PERIOD}&sortBy=day&sortOrder=asc"), &admin).await.json();

    assert_eq!(field(&page, "employeeName"), vec!["Анна Смирнова"]);
    assert_eq!(page["totals"]["totalSeconds"], 3 * 3600 + 1800);
    assert_eq!(found["totals"]["employeesCount"], 1);
    assert_eq!(found["totals"]["totalSeconds"], 3 * 3600);
    assert_eq!(field(&by_name, "employeeName"), vec!["Анна Смирнова", "Иван Петров"]);
    assert_eq!(daily["total"], 3);
    assert_eq!(field(&daily, "day"), vec!["2026-11-12", "2026-11-11"]);
    assert_eq!(field(&daily_asc, "day")[0], "2026-11-10");
}

#[sqlx::test]
async fn timeline_has_point_for_every_day(pool: PgPool) {
    let (app, admin, ivan) = seeded(pool).await;
    let period = "startDate=2026-11-09T00:00:00Z&endDate=2026-11-12T23:59:59Z";

    let points = app.get(&format!("/api/reports/timeline?{period}"), &admin).await.json();
    let own = app.get(&format!("/api/reports/timeline?{period}&employeeId={ivan}"), &admin).await.json();
    let missing = app.get("/api/reports/timeline", &admin).await;

    let days: Vec<&str> = points.as_array().into_iter().flatten().filter_map(|point| point["day"].as_str()).collect();
    assert_eq!(days, vec!["2026-11-09", "2026-11-10", "2026-11-11", "2026-11-12"]);
    assert_eq!(points[0]["totalDurationSeconds"], 0);
    assert_eq!(points[1]["totalDurationSeconds"], 7200);
    assert_eq!(points[3]["entriesCount"], 1);
    assert_eq!(own[3]["totalDurationSeconds"], 0);
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn audit_filters_by_action_and_actor(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let created = app.get("/api/audit/search?action=create", &admin).await.json();
    let by_actor = app.get("/api/audit/search?actorLogin=ADMIN&pageSize=1", &admin).await.json();
    let oldest = app.get("/api/audit/search?sortBy=createdAt&sortOrder=asc&pageSize=1", &admin).await.json();
    let too_long = app.get(&format!("/api/audit/search?actorLogin={}", "я".repeat(101)), &admin).await;

    assert_eq!(created["total"], 5);
    assert_eq!(by_actor["total"], 5);
    assert_eq!(oldest["items"][0]["entityLabel"], "Иван Петров");
    assert_eq!(too_long.status, StatusCode::BAD_REQUEST);
}
