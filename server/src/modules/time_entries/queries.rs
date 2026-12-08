use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::db;
use super::export::entries_csv;
use super::types::{TimeEntry, TimeEntrySearchQuery};
use crate::error::{AppError, AppResult};
use crate::modules::auth::CurrentUser;
use crate::modules::employees::{self, Employee};
use crate::shared::csv::CsvDocument;
use crate::shared::filter::{PeriodFilter, PeriodFilterQuery};
use crate::shared::pagination::Page;

const EMPLOYEE_NOT_FOUND_MESSAGE: &str = "Указанный сотрудник не существует";
const EMPLOYEE_INACTIVE_MESSAGE: &str = "Сотрудник деактивирован";
const ENTRY_NOT_FOUND_MESSAGE: &str = "Запись таймера не найдена";

pub async fn active(pool: &PgPool, user: &CurrentUser) -> AppResult<Vec<TimeEntry>> {
    match user.scoped_employee(None)? {
        None => Ok(db::find_all_running(pool).await?),
        Some(own_id) => Ok(db::find_running_by_employee(pool, own_id).await?.into_iter().collect()),
    }
}

pub async fn search(pool: &PgPool, user: &CurrentUser, query: TimeEntrySearchQuery) -> AppResult<Page<TimeEntry>> {
    let pagination = query.page.validate()?;
    let filter = scoped_filter(user, query.period)?;
    let items = db::search(pool, &filter, Some(pagination)).await?;
    let total = db::count(pool, &filter).await?;
    Ok(pagination.into_page(items, total))
}

pub async fn export(pool: &PgPool, user: &CurrentUser, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let filter = scoped_filter(user, query)?;
    let entries = db::search(pool, &filter, None).await?;
    Ok(entries_csv(&entries, filter.timezone))
}

pub async fn get_entry(executor: impl PgExecutor<'_>, id: Uuid) -> AppResult<TimeEntry> {
    db::find_by_id(executor, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_MESSAGE))
}

pub async fn active_employee(pool: &PgPool, id: Uuid) -> AppResult<Employee> {
    let employee = employees::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::validation(EMPLOYEE_NOT_FOUND_MESSAGE))?;
    match employee.is_active {
        true => Ok(employee),
        false => Err(AppError::validation(EMPLOYEE_INACTIVE_MESSAGE)),
    }
}

fn scoped_filter(user: &CurrentUser, query: PeriodFilterQuery) -> AppResult<PeriodFilter> {
    let mut filter = query.validate()?;
    filter.employee_id = user.scoped_employee(filter.employee_id)?;
    Ok(filter)
}
