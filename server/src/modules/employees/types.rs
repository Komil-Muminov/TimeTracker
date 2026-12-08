use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppResult;
use crate::modules::auth::CredentialsDto;
use crate::shared::pagination::{PageQuery, Pagination};
use crate::shared::sort::{SortKey, SortOrder, SortQuery, Sorting};
use crate::shared::text_filter::{like_pattern, parse_flag};
use crate::shared::validation::{TextRule, required_text};

pub const INVALID_FLAG_MESSAGE: &str = "Параметр includeInactive должен быть true или false";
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeOption {
    pub id: Uuid,
    pub name: String,
    pub position: String,
    pub is_active: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeSearchQuery {
    #[serde(default)]
    pub include_inactive: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub department: Option<String>,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(flatten)]
    pub sort: SortQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmployeeSort {
    CreatedAt,
    Name,
    Department,
    Position,
}

impl SortKey for EmployeeSort {
    const DEFAULT: Self = EmployeeSort::CreatedAt;
    const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
    const ALL: &'static [Self] =
        &[EmployeeSort::CreatedAt, EmployeeSort::Name, EmployeeSort::Department, EmployeeSort::Position];

    fn as_str(&self) -> &'static str {
        match self {
            EmployeeSort::CreatedAt => "createdAt",
            EmployeeSort::Name => "name",
            EmployeeSort::Department => "department",
            EmployeeSort::Position => "position",
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeOptionsQuery {
    #[serde(default)]
    pub include_inactive: Option<String>,
}

#[derive(Debug)]
pub struct EmployeeFilter {
    pub include_inactive: bool,
    pub own_id: Option<Uuid>,
    pub name: Option<String>,
    pub department: Option<String>,
    pub position: Option<String>,
    pub login: Option<String>,
    pub sorting: Sorting<EmployeeSort>,
    pub pagination: Pagination,
}

impl EmployeeSearchQuery {
    pub fn validate(self, own_id: Option<Uuid>) -> AppResult<EmployeeFilter> {
        Ok(EmployeeFilter {
            include_inactive: parse_flag(self.include_inactive, INVALID_FLAG_MESSAGE)?,
            own_id,
            name: like_pattern(self.name)?,
            department: like_pattern(self.department)?,
            position: like_pattern(self.position)?,
            login: like_pattern(self.login)?,
            sorting: self.sort.validate()?,
            pagination: self.page.validate()?,
        })
    }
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
