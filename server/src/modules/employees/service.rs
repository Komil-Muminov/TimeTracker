use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{EmployeeDto, Employee};
use crate::error::{AppError, AppResult};
use crate::modules::auth::{self, CurrentUser};

const NOT_FOUND_FOR_DELETE_MESSAGE: &str = "Сотрудник не найден для удаления";
const NOT_FOUND_MESSAGE: &str = "Сотрудник не найден";

pub async fn search(pool: &PgPool, user: &CurrentUser) -> AppResult<Vec<Employee>> {
    match user.scoped_employee(None)? {
        None => Ok(db::find_all(pool).await?),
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

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    match db::delete(pool, id).await? {
        true => Ok(()),
        false => Err(AppError::not_found(NOT_FOUND_FOR_DELETE_MESSAGE)),
    }
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Employee>> {
    Ok(db::find_by_id(pool, id).await?)
}
