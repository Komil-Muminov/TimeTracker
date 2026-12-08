use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::error::AppResult;
use crate::modules::auth::CurrentUser;
use crate::shared::pagination::{PageQuery, Pagination};
use crate::shared::sort::{SortKey, SortOrder, SortQuery, Sorting};
use crate::shared::text_filter::like_pattern;
use crate::shared::validation::{ensure_period, optional_datetime, optional_id};

const INVALID_ENTITY_ID_MESSAGE: &str = "Некорректный идентификатор объекта";

pub type Snapshot = Map<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_entity", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AuditEntity {
    Employee,
    TimeEntry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "audit_action", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Create,
    Update,
    Delete,
    Start,
    Stop,
    AutoStop,
    Deactivate,
    Activate,
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub user_id: Option<Uuid>,
    pub login: Option<String>,
}

impl Actor {
    pub fn user(user: &CurrentUser) -> Self {
        Self { user_id: Some(user.id), login: Some(user.login.clone()) }
    }

    pub fn system() -> Self {
        Self { user_id: None, login: None }
    }
}

pub trait Auditable {
    const ENTITY: AuditEntity;

    fn audit_id(&self) -> Uuid;
    fn audit_label(&self) -> String;
    fn audit_snapshot(&self) -> Snapshot;
}

#[derive(Debug)]
pub struct NewAuditRecord {
    pub entity_type: AuditEntity,
    pub entity_id: Uuid,
    pub entity_label: String,
    pub action: AuditAction,
    pub changes: Value,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditRecord {
    pub id: Uuid,
    pub entity_type: AuditEntity,
    pub entity_id: Uuid,
    pub entity_label: String,
    pub action: AuditAction,
    pub actor_login: Option<String>,
    pub changes: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditSearchQuery {
    #[serde(default)]
    pub entity_type: Option<AuditEntity>,
    #[serde(default)]
    pub entity_id: Option<String>,
    #[serde(default)]
    pub action: Option<AuditAction>,
    #[serde(default)]
    pub actor_login: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(flatten)]
    pub sort: SortQuery,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditSort {
    CreatedAt,
}

impl SortKey for AuditSort {
    const DEFAULT: Self = AuditSort::CreatedAt;
    const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
    const ALL: &'static [Self] = &[AuditSort::CreatedAt];

    fn as_str(&self) -> &'static str {
        "createdAt"
    }
}

#[derive(Debug)]
pub struct AuditFilter {
    pub entity_type: Option<AuditEntity>,
    pub entity_id: Option<Uuid>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub action: Option<AuditAction>,
    pub actor_login: Option<String>,
    pub sorting: Sorting<AuditSort>,
    pub pagination: Pagination,
}

impl AuditSearchQuery {
    pub fn validate(self) -> AppResult<AuditFilter> {
        let filter = AuditFilter {
            entity_type: self.entity_type,
            entity_id: optional_id(self.entity_id, INVALID_ENTITY_ID_MESSAGE)?,
            start_date: optional_datetime(self.start_date)?,
            end_date: optional_datetime(self.end_date)?,
            action: self.action,
            actor_login: like_pattern(self.actor_login)?,
            sorting: self.sort.validate()?,
            pagination: self.page.validate()?,
        };
        ensure_period(filter.start_date, filter.end_date)?;
        Ok(filter)
    }
}
