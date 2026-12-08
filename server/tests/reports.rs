mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::{Value, json};
use sqlx::PgPool;

const PERIOD: &str = "startDate=2026-11-01T00:00:00Z&endDate=2026-11-30T23:59:59Z";
const UTF8_BOM: char = '\u{FEFF}';

fn manual(employee_id: &str, task: &str, start: &str, end: &str) -> Value {
    json!({ "employeeId": employee_id, "taskDescription": task, "startTime": start, "endTime": end })
}

async fn seeded(pool: PgPool) -> (TestApp, String, String, String) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let ivan = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let anna = app.create_employee(&admin, "Анна Смирнова", "anna").await;
    let uri = "/api/time-entries/manual-create";
    for body in [
        manual(&ivan, "Утро", "2026-11-10T06:00:00Z", "2026-11-10T08:00:00Z"),
        manual(&ivan, "Поздний вечер", "2026-11-10T22:00:00Z", "2026-11-10T23:00:00Z"),
        manual(&anna, "=SUM(A1)", "2026-11-12T09:00:00Z", "2026-11-12T09:30:00Z"),
    ] {
        assert_eq!(app.post(uri, &admin, body).await.status, StatusCode::CREATED);
    }
    (app, admin, ivan, anna)
}

#[sqlx::test]
async fn summary_aggregates_hours_per_employee(pool: PgPool) {
    let (app, admin, _, _) = seeded(pool).await;

    let report = app.get(&format!("/api/reports/summary?{PERIOD}"), &admin).await.json();
    let summary = &report["items"];

    assert_eq!(report["totals"], json!({ "employeesCount": 2, "totalSeconds": 3 * 3600 + 1800, "totalTasks": 3, "activeCount": 0, "maxDurationSeconds": 3 * 3600 }));
    assert_eq!(summary[0]["employeeName"], "Иван Петров");
    assert_eq!(summary[0]["totalDurationSeconds"], 3 * 3600);
    assert_eq!(summary[0]["completedTasksCount"], 2);
    assert_eq!(summary[1]["totalDurationSeconds"], 1800);
}

#[sqlx::test]
async fn summary_hides_inactive_without_hours(pool: PgPool) {
    let (app, admin, _, _) = seeded(pool).await;
    let idle = app.create_employee(&admin, "Пётр Без Часов", "petr").await;
    app.patch(&format!("/api/employees/deactivate/{idle}"), &admin, json!({})).await;
    let empty_period = "startDate=2025-01-01T00:00:00Z&endDate=2025-01-31T23:59:59Z";

    let summary = app.get(&format!("/api/reports/summary?{PERIOD}"), &admin).await.json()["items"].clone();
    let names: Vec<&str> = summary.as_array().into_iter().flatten().filter_map(|row| row["employeeName"].as_str()).collect();

    assert!(!names.contains(&"Пётр Без Часов"));
    assert_eq!(names.len(), 2);
    assert!(app.get(&format!("/api/reports/summary?{empty_period}"), &admin).await.json()["items"].as_array().is_some());
}

#[sqlx::test]
async fn inactive_employee_with_hours_stays_in_summary(pool: PgPool) {
    let (app, admin, ivan, _) = seeded(pool).await;
    app.patch(&format!("/api/employees/deactivate/{ivan}"), &admin, json!({})).await;

    let summary = app.get(&format!("/api/reports/summary?{PERIOD}"), &admin).await.json()["items"].clone();

    assert_eq!(summary[0]["employeeName"], "Иван Петров");
    assert_eq!(summary[0]["isActive"], false);
}

#[sqlx::test]
async fn daily_groups_by_day_in_requested_timezone(pool: PgPool) {
    let (app, admin, ivan, _) = seeded(pool).await;
    let filter = format!("{PERIOD}&employeeId={ivan}");

    let utc = app.get(&format!("/api/reports/daily?{filter}"), &admin).await.json()["items"].clone();
    let dushanbe = app.get(&format!("/api/reports/daily?{filter}&timezone=Asia/Dushanbe"), &admin).await.json()["items"].clone();

    assert_eq!(utc.as_array().map(Vec::len), Some(1));
    assert_eq!(utc[0]["day"], "2026-11-10");
    assert_eq!(utc[0]["entriesCount"], 2);
    assert_eq!(dushanbe.as_array().map(Vec::len), Some(2));
    assert_eq!(dushanbe[0]["day"], "2026-11-11");
    assert_eq!(dushanbe[0]["totalDurationSeconds"], 3600);
}

#[sqlx::test]
async fn daily_requires_valid_period_and_timezone(pool: PgPool) {
    let (app, admin, _, _) = seeded(pool).await;
    let too_long = "startDate=2024-01-01T00:00:00Z&endDate=2026-01-01T00:00:00Z";

    let missing = app.get("/api/reports/daily", &admin).await;
    let long = app.get(&format!("/api/reports/daily?{too_long}"), &admin).await;
    let bad_zone = app.get(&format!("/api/reports/daily?{PERIOD}&timezone=Mars/Base"), &admin).await;
    let reversed = app
        .get("/api/reports/daily?startDate=2026-11-30T00:00:00Z&endDate=2026-11-01T00:00:00Z", &admin)
        .await;

    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
    assert_eq!(long.status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_zone.error(), "Некорректный часовой пояс");
    assert_eq!(reversed.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn reports_csv_is_excel_friendly(pool: PgPool) {
    let (app, admin, _, _) = seeded(pool).await;

    let summary = app.get(&format!("/api/reports/export-summary?{PERIOD}"), &admin).await;
    let daily = app.get(&format!("/api/reports/export-daily?{PERIOD}&timezone=Asia/Dushanbe"), &admin).await;

    assert_eq!(summary.headers["content-type"], "text/csv; charset=utf-8");
    assert!(summary.headers["content-disposition"].to_str().unwrap_or_default().contains("report-summary.csv"));
    assert!(summary.text.starts_with(UTF8_BOM));
    assert!(summary.text.contains("Иван Петров;Разработчик;Разработка;3:00;10800;2;Активен"));
    assert!(daily.text.contains("11.11.2026;Иван Петров;1:00;3600;1"));
}

#[sqlx::test]
async fn entries_csv_escapes_formulas_and_respects_timezone(pool: PgPool) {
    let (app, admin, _, anna) = seeded(pool).await;

    let csv = app
        .get(&format!("/api/time-entries/export?employeeId={anna}&timezone=Asia/Dushanbe"), &admin)
        .await
        .text;

    assert!(csv.contains("Анна Смирнова;'=SUM(A1);12.11.2026 14:00;12.11.2026 14:30;0:30;1800;Завершено;нет"));
}

#[sqlx::test]
async fn employee_export_contains_only_own_entries(pool: PgPool) {
    let (app, _, _, _) = seeded(pool).await;
    let employee = app.employee_cookie("anna").await;

    let csv = app.get("/api/time-entries/export", &employee).await;
    let report = app.get("/api/reports/export-summary", &employee).await;

    assert_eq!(csv.status, StatusCode::OK);
    assert!(csv.text.contains("Анна Смирнова"));
    assert!(!csv.text.contains("Иван Петров"));
    assert_eq!(report.status, StatusCode::FORBIDDEN);
}
