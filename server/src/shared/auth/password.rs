use std::sync::LazyLock;

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

use crate::error::{AppError, AppResult};

const DUMMY_PASSWORD: &str = "timing-attack-protection";

static DUMMY_HASH: LazyLock<Option<String>> = LazyLock::new(|| hash_blocking(DUMMY_PASSWORD).ok());

pub async fn hash(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || hash_blocking(&password))
        .await
        .map_err(|err| AppError::internal(format!("сбой потока хэширования: {err}")))?
}

pub async fn verify(password: String, stored_hash: Option<String>) -> AppResult<bool> {
    tokio::task::spawn_blocking(move || {
        let is_known_user = stored_hash.is_some();
        let target = stored_hash.or_else(|| DUMMY_HASH.clone());
        let matches = target.is_some_and(|hash| verify_blocking(&password, &hash));
        is_known_user && matches
    })
    .await
    .map_err(|err| AppError::internal(format!("сбой потока проверки пароля: {err}")))
}

fn hash_blocking(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::internal(format!("не удалось захэшировать пароль: {err}")))
}

fn verify_blocking(password: &str, stored_hash: &str) -> bool {
    PasswordHash::new(stored_hash)
        .is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}
