use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::db;
use super::types::{
    Employee, EmployeeDto, EmployeeOption, EmployeeOptionsQuery, EmployeeSearchQuery, INVALID_FLAG_MESSAGE,
};
use crate::error::{AppError, AppResult};
use crate::modules::audit::{self, Actor, AuditAction};
use crate::modules::auth::{self, CurrentUser};
use crate::modules::time_entries;
use crate::shared::pagination::Page;
use crate::shared::text_filter::parse_flag;

const NOT_FOUND_MESSAGE: &str = "Сотрудник не найден";
const ALREADY_INACTIVE_MESSAGE: &str = "Сотрудник уже деактивирован";
const ALREADY_ACTIVE_MESSAGE: &str = "Сотрудник уже активен";
const PASSWORD_FIELD: &str = "password";

pub async fn search(pool: &PgPool, user: &CurrentUser, query: EmployeeSearchQuery) -> AppResult<Page<Employee>> {
    let filter = query.validate(user.scoped_employee(None)?)?;
    let items = db::search(pool, &filter).await?;
    let total = db::count(pool, &filter).await?;
    Ok(filter.pagination.into_page(items, total))
}

pub async fn options(pool: &PgPool, user: &CurrentUser, query: EmployeeOptionsQuery) -> AppResult<Vec<EmployeeOption>> {
    let include_inactive = parse_flag(query.include_inactive, INVALID_FLAG_MESSAGE)?;
    Ok(db::options(pool, include_inactive, user.scoped_employee(None)?).await?)
}

pub async fn create(pool: &PgPool, actor: &Actor, dto: EmployeeDto) -> AppResult<Employee> {
    let (new_employee, credentials_dto) = dto.validate()?;
    let credentials = auth::prepare_credentials(credentials_dto).await?;

    let mut tx = pool.begin().await?;
    let inserted = db::insert(&mut *tx, &new_employee).await?;
    auth::create_employee_user(&mut *tx, inserted.id, &credentials).await?;
    let employee = Employee { login: Some(credentials.login), ..inserted };
    let changes = audit::changes(None, Some(&employee));
    audit::record(&mut *tx, actor, AuditAction::Create, &employee, changes).await?;
    tx.commit().await?;
    Ok(employee)
}

pub async fn update(pool: &PgPool, actor: &Actor, id: Uuid, dto: EmployeeDto) -> AppResult<Employee> {
    let (changes, access_dto) = dto.validate()?;
    let access_changes = auth::prepare_access_changes(access_dto).await?;
    let is_password_changed = access_changes.password_hash.is_some();

    let mut tx = pool.begin().await?;
    let before = fetch_employee(&mut tx, id).await?;
    let updated = db::update(&mut *tx, id, &changes)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_MESSAGE))?;
    let login = auth::apply_employee_access(&mut tx, id, access_changes).await?;
    let employee = Employee { login, ..updated };

    let mut diff = audit::changes(Some(&before), Some(&employee));
    if is_password_changed {
        audit::mark_secret_changed(&mut diff, PASSWORD_FIELD);
    }
    audit::record(&mut *tx, actor, AuditAction::Update, &employee, diff).await?;
    tx.commit().await?;
    Ok(employee)
}

pub async fn deactivate(pool: &PgPool, actor: &Actor, id: Uuid) -> AppResult<Employee> {
    let mut tx = pool.begin().await?;
    let before = fetch_employee(&mut tx, id).await?;
    if !db::deactivate(&mut *tx, id).await? {
        return Err(AppError::conflict(ALREADY_INACTIVE_MESSAGE));
    }
    time_entries::stop_running_for_employee(&mut tx, id, actor).await?;
    let employee = finish_state_change(&mut tx, actor, AuditAction::Deactivate, &before).await?;
    tx.commit().await?;
    Ok(employee)
}

pub async fn activate(pool: &PgPool, actor: &Actor, id: Uuid) -> AppResult<Employee> {
    let mut tx = pool.begin().await?;
    let before = fetch_employee(&mut tx, id).await?;
    if !db::activate(&mut *tx, id).await? {
        return Err(AppError::conflict(ALREADY_ACTIVE_MESSAGE));
    }
    let employee = finish_state_change(&mut tx, actor, AuditAction::Activate, &before).await?;
    tx.commit().await?;
    Ok(employee)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Employee>> {
    Ok(db::find_by_id(pool, id).await?)
}

async fn finish_state_change(
    conn: &mut PgConnection,
    actor: &Actor,
    action: AuditAction,
    before: &Employee,
) -> AppResult<Employee> {
    let employee = fetch_employee(conn, before.id).await?;
    let changes = audit::changes(Some(before), Some(&employee));
    audit::record(&mut *conn, actor, action, &employee, changes).await?;
    Ok(employee)
}

async fn fetch_employee(conn: &mut PgConnection, id: Uuid) -> AppResult<Employee> {
    db::find_by_id(&mut *conn, id)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_MESSAGE))
}
