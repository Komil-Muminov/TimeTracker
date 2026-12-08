use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{Employee, EmployeeDto, EmployeeSearchQuery};
use crate::error::{AppError, AppResult};
use crate::modules::auth::{self, CurrentUser};
use crate::modules::time_entries;

const NOT_FOUND_MESSAGE: &str = "Сотрудник не найден";
const ALREADY_INACTIVE_MESSAGE: &str = "Сотрудник уже деактивирован";
const ALREADY_ACTIVE_MESSAGE: &str = "Сотрудник уже активен";

pub async fn search(pool: &PgPool, user: &CurrentUser, query: EmployeeSearchQuery) -> AppResult<Vec<Employee>> {
    match user.scoped_employee(None)? {
        None => Ok(db::find_all(pool, query.include_inactive.unwrap_or(false)).await?),
        Some(own_id) => Ok(db::find_by_id(pool, own_id).await?.into_iter().collect()),
    }
}

pub async fn create(pool: &PgPool, dto: EmployeeDto) -> AppResult<Employee> {
    let (new_employee, credentials_dto) = dto.validate()?;
    let credentials = auth::prepare_credentials(credentials_dto).await?;

    let mut tx = pool.begin().await?;
    let employee = db::insert(&mut *tx, &new_employee).await?;
    auth::create_employee_user(&mut *tx, employee.id, &credentials).await?;
    tx.commit().await?;

    Ok(Employee {
        login: Some(credentials.login),
        ..employee
    })
}

pub async fn update(pool: &PgPool, id: Uuid, dto: EmployeeDto) -> AppResult<Employee> {
    let (changes, access_dto) = dto.validate()?;
    let access_changes = auth::prepare_access_changes(access_dto).await?;

    let mut tx = pool.begin().await?;
    let employee = db::update(&mut *tx, id, &changes)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_MESSAGE))?;
    let login = auth::apply_employee_access(&mut tx, id, access_changes).await?;
    tx.commit().await?;

    Ok(Employee { login, ..employee })
}

pub async fn deactivate(pool: &PgPool, id: Uuid) -> AppResult<Employee> {
    let mut tx = pool.begin().await?;
    if !db::deactivate(&mut *tx, id).await? {
        return Err(state_error(pool, id, ALREADY_INACTIVE_MESSAGE).await);
    }
    time_entries::stop_running_for_employee(&mut *tx, id).await?;
    tx.commit().await?;
    get_by_id(pool, id).await
}

pub async fn activate(pool: &PgPool, id: Uuid) -> AppResult<Employee> {
    if !db::activate(pool, id).await? {
        return Err(state_error(pool, id, ALREADY_ACTIVE_MESSAGE).await);
    }
    get_by_id(pool, id).await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Employee>> {
    Ok(db::find_by_id(pool, id).await?)
}

async fn get_by_id(pool: &PgPool, id: Uuid) -> AppResult<Employee> {
    db::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_MESSAGE))
}

async fn state_error(pool: &PgPool, id: Uuid, conflict_message: &str) -> AppError {
    match db::find_by_id(pool, id).await {
        Ok(Some(_)) => AppError::conflict(conflict_message),
        Ok(None) => AppError::not_found(NOT_FOUND_MESSAGE),
        Err(err) => AppError::from(err),
    }
}
