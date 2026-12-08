use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

const ALGORITHM: Algorithm = Algorithm::HS256;

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    ver: i32,
    iat: i64,
    exp: i64,
}

pub struct JwtKeys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
    ttl: Duration,
}

impl JwtKeys {
    pub fn new(secret: &str, ttl_hours: i64) -> Result<Self, jsonwebtoken::errors::Error> {
        let mut validation = Validation::new(ALGORITHM);
        validation.leeway = 0;
        Ok(Self {
            encoding: EncodingKey::from_secret(secret.as_bytes())?,
            decoding: DecodingKey::from_secret(secret.as_bytes())?,
            validation,
            ttl: Duration::hours(ttl_hours),
        })
    }

    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    pub fn issue(&self, user_id: Uuid, session_version: i32) -> AppResult<String> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id,
            ver: session_version,
            iat: now.timestamp(),
            exp: (now + self.ttl).timestamp(),
        };
        encode(&Header::new(ALGORITHM), &claims, &self.encoding)
            .map_err(|err| AppError::internal(format!("не удалось выпустить JWT: {err}")))
    }

    pub fn verify(&self, token: &str) -> Option<(Uuid, i32)> {
        decode::<Claims>(token, &self.decoding, &self.validation)
            .ok()
            .map(|data| (data.claims.sub, data.claims.ver))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "unit-test-secret-unit-test-secret-1";

    fn keys(secret: &str) -> JwtKeys {
        JwtKeys::new(secret, 1).unwrap_or_else(|err| panic!("ключи JWT: {err}"))
    }

    #[test]
    fn issued_token_is_verified() {
        let keys = keys(SECRET);
        let user_id = Uuid::new_v4();
        let token = keys.issue(user_id, 3).unwrap_or_default();
        assert_eq!(keys.verify(&token), Some((user_id, 3)));
    }

    #[test]
    fn token_with_foreign_secret_is_rejected() {
        let token = keys("another-secret-another-secret-12345").issue(Uuid::new_v4(), 0).unwrap_or_default();
        assert_eq!(keys(SECRET).verify(&token), None);
        assert_eq!(keys(SECRET).verify("garbage"), None);
    }

    #[test]
    fn expired_token_is_rejected() {
        let keys = keys(SECRET);
        let claims = Claims { sub: Uuid::new_v4(), ver: 0, iat: 0, exp: Utc::now().timestamp() - 10 };
        let token = encode(&Header::new(ALGORITHM), &claims, &keys.encoding).unwrap_or_default();
        assert_eq!(keys.verify(&token), None);
    }
}
