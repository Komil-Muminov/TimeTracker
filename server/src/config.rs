use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::str::FromStr;

const ROOT_ENV_FILE: &str = "../.env";
const DEFAULT_HOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const DEFAULT_PORT: u16 = 5000;
const DEFAULT_MAX_CONNECTIONS: u32 = 10;
const DEFAULT_CORS_ORIGIN: &str = "http://localhost:3000";
const DEFAULT_JWT_TTL_HOURS: i64 = 12;
const MIN_JWT_SECRET_LEN: usize = 32;
const DEFAULT_MAX_TIMER_HOURS: i64 = 12;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("переменная окружения {0} не задана")]
    Missing(&'static str),
    #[error("переменная окружения {0} имеет некорректное значение")]
    Invalid(&'static str),
    #[error("JWT_SECRET должен быть не короче {MIN_JWT_SECRET_LEN} символов")]
    WeakJwtSecret,
}

#[derive(Debug, Clone)]
pub struct AdminBootstrap {
    pub login: String,
    pub password: String,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: IpAddr,
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    pub cors_origin: String,
    pub seed_demo_data: bool,
    pub demo_user_password: Option<String>,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub cookie_secure: bool,
    pub admin_bootstrap: Option<AdminBootstrap>,
    pub max_timer_hours: i64,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            host: parse_or("HOST", DEFAULT_HOST)?,
            port: parse_or("PORT", DEFAULT_PORT)?,
            database_url: required("DATABASE_URL")?,
            db_max_connections: parse_or("DB_MAX_CONNECTIONS", DEFAULT_MAX_CONNECTIONS)?,
            cors_origin: optional("CORS_ORIGIN").unwrap_or_else(|| DEFAULT_CORS_ORIGIN.to_owned()),
            seed_demo_data: parse_or("SEED_DEMO_DATA", false)?,
            demo_user_password: optional("DEMO_USER_PASSWORD"),
            jwt_secret: jwt_secret()?,
            jwt_ttl_hours: parse_positive("JWT_TTL_HOURS", DEFAULT_JWT_TTL_HOURS)?,
            cookie_secure: parse_or("COOKIE_SECURE", false)?,
            admin_bootstrap: admin_bootstrap(),
            max_timer_hours: parse_positive("MAX_TIMER_HOURS", DEFAULT_MAX_TIMER_HOURS)?,
        })
    }

    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

pub fn load_env_file() {
    let root_env = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROOT_ENV_FILE);
    dotenvy::from_path(root_env).ok();
}

fn jwt_secret() -> Result<String, ConfigError> {
    let secret = required("JWT_SECRET")?;
    match secret.chars().count() >= MIN_JWT_SECRET_LEN {
        true => Ok(secret),
        false => Err(ConfigError::WeakJwtSecret),
    }
}

fn admin_bootstrap() -> Option<AdminBootstrap> {
    Some(AdminBootstrap {
        login: optional("ADMIN_LOGIN")?,
        password: optional("ADMIN_PASSWORD")?,
    })
}

fn optional(key: &'static str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn required(key: &'static str) -> Result<String, ConfigError> {
    optional(key).ok_or(ConfigError::Missing(key))
}

fn parse_or<T: FromStr>(key: &'static str, default: T) -> Result<T, ConfigError> {
    optional(key).map_or(Ok(default), |raw| raw.parse().map_err(|_| ConfigError::Invalid(key)))
}

fn parse_positive(key: &'static str, default: i64) -> Result<i64, ConfigError> {
    let value = parse_or(key, default)?;
    match value > 0 {
        true => Ok(value),
        false => Err(ConfigError::Invalid(key)),
    }
}
