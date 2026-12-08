use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppResult;
use crate::modules::auth::CredentialsDto;
use crate::shared::validation::{TextRule, required_text};

const NAME_RULE: TextRule = TextRule {
    label: "Имя",
    max_len: 150,
    required_message: "Имя сотрудника обязательно",
};
const POSITION_RULE: TextRule = TextRule {
    label: "Должность",
    max_len: 150,
    required_message: "Должность сотрудника обязательна",
};
const DEPARTMENT_RULE: TextRule = TextRule {
    label: "Отдел",
    max_len: 150,
    required_message: "Отдел сотрудника обязателен",
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Employee {
    pub id: Uuid,
    pub name: String,
    pub position: String,
    pub department: String,
    pub login: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeSearchQuery {
    #[serde(default)]
    pub include_inactive: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDto {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub department: Option<String>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug)]
pub struct NewEmployee {
    pub name: String,
    pub position: String,
    pub department: String,
}

impl EmployeeDto {
    pub fn validate(self) -> AppResult<(NewEmployee, CredentialsDto)> {
        let employee = NewEmployee {
            name: required_text(self.name, &NAME_RULE)?,
            position: required_text(self.position, &POSITION_RULE)?,
            department: required_text(self.department, &DEPARTMENT_RULE)?,
        };
        let credentials = CredentialsDto {
            login: self.login,
            password: self.password,
        };
        Ok((employee, credentials))
    }
}
