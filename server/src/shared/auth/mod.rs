pub mod cookie;
pub mod jwt;
pub mod password;
pub mod throttle;

use crate::config::AppConfig;
use jwt::JwtKeys;
use throttle::LoginThrottle;

pub struct AuthSettings {
    pub jwt: JwtKeys,
    pub cookie_secure: bool,
    pub login_throttle: LoginThrottle,
}

impl AuthSettings {
    pub fn from_config(config: &AppConfig) -> Result<Self, jsonwebtoken::errors::Error> {
        Ok(Self {
            jwt: JwtKeys::new(&config.jwt_secret, config.jwt_ttl_hours)?,
            cookie_secure: config.cookie_secure,
            login_throttle: LoginThrottle::default(),
        })
    }
}
