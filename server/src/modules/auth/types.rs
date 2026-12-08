use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::shared::validation::{TextRule, required_text};

pub const UNAUTHORIZED_MESSAGE: &str = "Требуется авторизация";
pub const FORBIDDEN_MESSAGE: &str = "Недостаточно прав для выполнения операции";
const LOGIN_MIN_LEN: usize = 3;
const PASSWORD_MIN_LEN: usize = 8;
const LOGIN_FORMAT_MESSAGE: &str = "Логин может содержать только латиницу, цифры и символы . _ -";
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
}

#[derive(Debug)]
pub struct StoredCredentials {
    pub id: Uuid,
    pub password_hash: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsDto {
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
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

impl CredentialsDto {
    pub fn validate_for_login(self) -> AppResult<Credentials> {
        Ok(Credentials {
            login: required_text(self.login, &LOGIN_RULE)?,
            password: required_text(self.password, &PASSWORD_RULE)?,
        })
    }

    pub fn validate_for_create(self) -> AppResult<Credentials> {
        let credentials = self.validate_for_login()?;
        let login_len = credentials.login.chars().count();
        let is_login_format_valid = credentials
            .login
            .chars()
            .all(|symbol| symbol.is_ascii_alphanumeric() || matches!(symbol, '.' | '_' | '-'));

        if login_len < LOGIN_MIN_LEN || !is_login_format_valid {
            return Err(AppError::validation(format!(
                "{LOGIN_FORMAT_MESSAGE}, длина от {LOGIN_MIN_LEN} символов"
            )));
        }
        if credentials.password.chars().count() < PASSWORD_MIN_LEN {
            return Err(AppError::validation(format!(
                "Пароль должен быть не короче {PASSWORD_MIN_LEN} символов"
            )));
        }
        Ok(credentials)
    }
}

impl CurrentUser {
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }

    pub fn scoped_employee(&self, requested: Option<Uuid>) -> AppResult<Option<Uuid>> {
        match self.role {
            UserRole::Admin => Ok(requested),
            UserRole::Employee => {
                let own = self.own_employee_id()?;
                match requested {
                    Some(id) if id != own => Err(AppError::forbidden(FORBIDDEN_MESSAGE)),
                    _ => Ok(Some(own)),
                }
            }
        }
    }

    pub fn ensure_can_act_for(&self, employee_id: Uuid) -> AppResult<()> {
        self.scoped_employee(Some(employee_id)).map(|_| ())
    }

    fn own_employee_id(&self) -> AppResult<Uuid> {
        self.employee_id.ok_or_else(|| AppError::forbidden(FORBIDDEN_MESSAGE))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<CurrentUser>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))
    }
}
