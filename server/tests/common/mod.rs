#![allow(dead_code)]

pub mod time;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::header::{CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use timetracker_server::app::build_router;
use timetracker_server::config::{AdminBootstrap, AppConfig};
use timetracker_server::modules::auth;
use timetracker_server::shared::auth::AuthSettings;
use timetracker_server::state::AppState;

pub const ADMIN_LOGIN: &str = "admin";
pub const ADMIN_PASSWORD: &str = "admin-password-123";
pub const EMPLOYEE_PASSWORD: &str = "employee-pass-1";
const JWT_SECRET: &str = "test-secret-test-secret-test-secret-42";
const CLIENT_IP: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub text: String,
}

impl TestResponse {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }

    pub fn error(&self) -> String {
        self.json()["error"].as_str().unwrap_or_default().to_owned()
    }

    pub fn session_cookie(&self) -> Option<String> {
        let raw = self.headers.get(SET_COOKIE)?.to_str().ok()?;
        raw.split(';').next().map(str::to_owned)
    }
}

#[derive(Clone)]
pub struct TestApp {
    pub pool: PgPool,
    router: Router,
}

impl TestApp {
    pub async fn new(pool: PgPool) -> Self {
        let config = test_config();
        auth::ensure_admin(&pool, config.admin_bootstrap.as_ref()).await.expect("админ создан");
        let state = AppState {
            db: pool.clone(),
            auth: Arc::new(AuthSettings::from_config(&config).expect("настройки авторизации")),
        };
        let router = build_router(state, &config)
            .expect("роутер собран")
            .layer(MockConnectInfo(SocketAddr::new(CLIENT_IP, 0)));
        Self { pool, router }
    }

    pub async fn request(&self, method: Method, uri: &str, cookie: Option<&str>, body: Option<Value>) -> TestResponse {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(cookie) = cookie {
            builder = builder.header(COOKIE, cookie);
        }
        let body = match body {
            Some(value) => {
                builder = builder.header(CONTENT_TYPE, "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = self
            .router
            .clone()
            .oneshot(builder.body(body).expect("запрос собран"))
            .await
            .expect("ответ получен");
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.expect("тело прочитано").to_bytes();
        TestResponse { status, headers, text: String::from_utf8_lossy(&bytes).into_owned() }
    }

    pub async fn get(&self, uri: &str, cookie: &str) -> TestResponse {
        self.request(Method::GET, uri, Some(cookie), None).await
    }

    pub async fn post(&self, uri: &str, cookie: &str, body: Value) -> TestResponse {
        self.request(Method::POST, uri, Some(cookie), Some(body)).await
    }

    pub async fn patch(&self, uri: &str, cookie: &str, body: Value) -> TestResponse {
        self.request(Method::PATCH, uri, Some(cookie), Some(body)).await
    }

    pub async fn delete(&self, uri: &str, cookie: &str) -> TestResponse {
        self.request(Method::DELETE, uri, Some(cookie), None).await
    }

    pub async fn login(&self, login: &str, password: &str) -> TestResponse {
        let body = json!({ "login": login, "password": password });
        self.request(Method::POST, "/api/auth/login", None, Some(body)).await
    }

    pub async fn admin_cookie(&self) -> String {
        self.login(ADMIN_LOGIN, ADMIN_PASSWORD).await.session_cookie().expect("cookie админа")
    }

    pub async fn create_employee(&self, admin: &str, name: &str, login: &str) -> String {
        let body = json!({
            "name": name,
            "position": "Разработчик",
            "department": "Разработка",
            "login": login,
            "password": EMPLOYEE_PASSWORD
        });
        let response = self.post("/api/employees/create", admin, body).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.text);
        response.json()["id"].as_str().expect("id сотрудника").to_owned()
    }

    pub async fn employee_cookie(&self, login: &str) -> String {
        self.login(login, EMPLOYEE_PASSWORD).await.session_cookie().expect("cookie сотрудника")
    }
}

fn test_config() -> AppConfig {
    AppConfig {
        host: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port: 0,
        database_url: String::new(),
        db_max_connections: 5,
        cors_origin: "http://localhost:3000".to_owned(),
        seed_demo_data: false,
        demo_user_password: None,
        jwt_secret: JWT_SECRET.to_owned(),
        jwt_ttl_hours: 1,
        cookie_secure: false,
        admin_bootstrap: Some(AdminBootstrap {
            login: ADMIN_LOGIN.to_owned(),
            password: ADMIN_PASSWORD.to_owned(),
        }),
        max_timer_hours: 12,
    }
}
