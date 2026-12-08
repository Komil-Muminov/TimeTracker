use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{CreateEmployeeDto, Employee};
use crate::error::{AppError, AppResult};

const NOT_FOUND_FOR_DELETE_MESSAGE: &str = "Сотрудник не найден для удаления";

pub async fn search(pool: &PgPool) -> AppResult<Vec<Employee>> {
    Ok(db::find_all(pool).await?)
}

pub async fn create(pool: &PgPool, dto: CreateEmployeeDto) -> AppResult<Employee> {
    let new_employee = dto.validate()?;
    Ok(db::insert(pool, &new_employee).await?)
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
