pub mod cookie;
pub mod jwt;
pub mod password;

use crate::config::AppConfig;
use jwt::JwtKeys;

pub struct AuthSettings {
    pub jwt: JwtKeys,
    pub cookie_secure: bool,
}

impl AuthSettings {
    pub fn from_config(config: &AppConfig) -> Result<Self, jsonwebtoken::errors::Error> {
        Ok(Self {
            jwt: JwtKeys::new(&config.jwt_secret, config.jwt_ttl_hours)?,
            cookie_secure: config.cookie_secure,
        })
    }
}
