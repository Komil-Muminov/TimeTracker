use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::shared::validation::{TextRule, required_text};

pub const UNAUTHORIZED_MESSAGE: &str = "Требуется авторизация";
pub const FORBIDDEN_MESSAGE: &str = "Недостаточно прав для выполнения операции";
const LOGIN_MIN_LEN: usize = 3;
const PASSWORD_MIN_LEN: usize = 8;
const LOGIN_RULE: TextRule = TextRule {
    label: "Логин",
    max_len: 50,
    required_message: "Логин обязателен",
};
const PASSWORD_RULE: TextRule = TextRule {
    label: "Пароль",
    max_len: 128,
    required_message: "Пароль обязателен",
};
const CURRENT_PASSWORD_RULE: TextRule = TextRule {
    label: "Текущий пароль",
    max_len: 128,
    required_message: "Укажите текущий пароль",
};
const NEW_PASSWORD_RULE: TextRule = TextRule {
    label: "Новый пароль",
    max_len: 128,
    required_message: "Укажите новый пароль",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    Employee,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentUser {
    pub id: Uuid,
    pub login: String,
    pub role: UserRole,
    pub employee_id: Option<Uuid>,
    pub employee_name: Option<String>,
    #[serde(skip)]
    pub session_version: i32,
}

#[derive(Debug)]
pub struct StoredCredentials {
    pub id: Uuid,
    pub password_hash: String,
}

#[derive(Debug)]
pub struct EmployeeAccount {
    pub id: Uuid,
    pub login: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsDto {
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePasswordDto {
    #[serde(default)]
    pub current_password: Option<String>,
    #[serde(default)]
    pub new_password: Option<String>,
}

#[derive(Debug)]
pub struct Credentials {
    pub login: String,
    pub password: String,
}

#[derive(Debug)]
pub struct HashedCredentials {
    pub login: String,
    pub password_hash: String,
}

#[derive(Debug)]
pub struct AccessChanges {
    pub login: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug)]
pub struct HashedAccessChanges {
    pub login: Option<String>,
    pub password_hash: Option<String>,
}

#[derive(Debug)]
pub struct PasswordChange {
    pub current_password: String,
    pub new_password: String,
}

impl CredentialsDto {
    pub fn validate_for_login(self) -> AppResult<Credentials> {
        Ok(Credentials {
            login: required_text(self.login, &LOGIN_RULE)?,
            password: required_text(self.password, &PASSWORD_RULE)?,
        })
    }

    pub fn validate_for_create(self) -> AppResult<Credentials> {
        let Credentials { login, password } = self.validate_for_login()?;
        Ok(Credentials {
            login: validate_login_format(login)?,
            password: validate_password_strength(password)?,
        })
    }

    pub fn validate_for_update(self) -> AppResult<AccessChanges> {
        let login = non_blank(self.login)
            .map(|raw| required_text(Some(raw), &LOGIN_RULE).and_then(validate_login_format))
            .transpose()?;
        let password = non_blank(self.password)
            .map(|raw| required_text(Some(raw), &PASSWORD_RULE).and_then(validate_password_strength))
            .transpose()?;
        Ok(AccessChanges { login, password })
    }
}

impl UpdatePasswordDto {
    pub fn validate(self) -> AppResult<PasswordChange> {
        Ok(PasswordChange {
            current_password: required_text(self.current_password, &CURRENT_PASSWORD_RULE)?,
            new_password: required_text(self.new_password, &NEW_PASSWORD_RULE)
                .and_then(validate_password_strength)?,
        })
    }
}

fn validate_login_format(login: String) -> AppResult<String> {
    let is_format_valid = login
        .chars()
        .all(|symbol| symbol.is_ascii_alphanumeric() || matches!(symbol, '.' | '_' | '-'));
    match is_format_valid && login.chars().count() >= LOGIN_MIN_LEN {
        true => Ok(login),
        false => Err(AppError::validation(format!(
            "Логин может содержать только латиницу, цифры и символы . _ -, длина от {LOGIN_MIN_LEN} символов"
        ))),
    }
}

fn validate_password_strength(password: String) -> AppResult<String> {
    match password.chars().count() >= PASSWORD_MIN_LEN {
        true => Ok(password),
        false => Err(AppError::validation(format!(
            "Пароль должен быть не короче {PASSWORD_MIN_LEN} символов"
        ))),
    }
}

fn non_blank(value: Option<String>) -> Option<String> {
    value.filter(|raw| !raw.trim().is_empty())
}
