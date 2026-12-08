mod common;

use axum::http::StatusCode;
use common::TestApp;
use common::time::Clock;
use serde_json::{Value, json};
use sqlx::PgPool;

const ENTRIES: i64 = 7;

async fn seeded(pool: PgPool) -> (TestApp, String, String) {
    let app = TestApp::new(pool).await;
    let admin = app.admin_cookie().await;
    let id = app.create_employee(&admin, "Иван Петров", "ivan").await;
    let clock = Clock::now();
    for index in 0..ENTRIES {
        let start = 60 * (index + 2);
        let body = json!({
            "employeeId": id,
            "taskDescription": format!("Задача {index}"),
            "startTime": clock.ago(start),
            "endTime": clock.ago(start - 30)
        });
        assert_eq!(app.post("/api/time-entries/manual-create", &admin, body).await.status, StatusCode::CREATED);
    }
    (app, admin, id)
}

fn tasks(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["taskDescription"].as_str().map(str::to_owned))
        .collect()
}

#[sqlx::test]
async fn pages_split_entries_newest_first(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let first = app.get("/api/time-entries/search?page=1&pageSize=3", &admin).await.json();
    let last = app.get("/api/time-entries/search?page=3&pageSize=3", &admin).await.json();
    let beyond = app.get("/api/time-entries/search?page=4&pageSize=3", &admin).await.json();

    assert_eq!(first["total"], ENTRIES);
    assert_eq!(first["page"], 1);
    assert_eq!(first["pageSize"], 3);
    assert_eq!(tasks(&first), vec!["Задача 0", "Задача 1", "Задача 2"]);
    assert_eq!(tasks(&last), vec!["Задача 6"]);
    assert_eq!(tasks(&beyond), Vec::<String>::new());
    assert_eq!(beyond["total"], ENTRIES);
}

#[sqlx::test]
async fn default_page_size_is_twenty(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let page = app.get("/api/time-entries/search", &admin).await.json();

    assert_eq!(page["pageSize"], 20);
    assert_eq!(tasks(&page).len() as i64, ENTRIES);
}

#[sqlx::test]
async fn total_respects_filters(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;
    let other = app.create_employee(&admin, "Анна Смирнова", "anna").await;

    let filtered = app.get(&format!("/api/time-entries/search?employeeId={other}"), &admin).await.json();

    assert_eq!(filtered["total"], 0);
}

#[sqlx::test]
async fn invalid_paging_is_rejected(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    for query in ["page=0", "page=-1", "page=abc", "pageSize=0", "pageSize=101"] {
        let response = app.get(&format!("/api/time-entries/search?{query}"), &admin).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{query}");
    }
}

#[sqlx::test]
async fn export_ignores_paging_and_returns_whole_period(pool: PgPool) {
    let (app, admin, _) = seeded(pool).await;

    let csv = app.get("/api/time-entries/export?page=1&pageSize=1", &admin).await.text;

    assert_eq!(csv.lines().count() as i64, ENTRIES + 1);
}
