use chrono_tz::Tz;
use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::export::entries_csv;
use super::rules::{ensure_time_changes_allowed, ensure_valid_period, map_write_error};
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry, TimeEntryStatus, UpdateTimeEntryDto};
use crate::error::{AppError, AppResult};
use crate::modules::auth::CurrentUser;
use crate::modules::employees::{self, Employee};
use crate::shared::csv::CsvDocument;
use crate::shared::filter::PeriodFilterQuery;

const EMPLOYEE_NOT_FOUND_MESSAGE: &str = "Указанный сотрудник не существует";
const EMPLOYEE_INACTIVE_MESSAGE: &str = "Сотрудник деактивирован";
const ENTRY_NOT_FOUND_MESSAGE: &str = "Запись таймера не найдена";
const ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE: &str = "Запись не найдена для удаления";
const ALREADY_STOPPED_MESSAGE: &str = "Этот таймер уже был остановлен ранее";
const ENTRY_CHANGED_MESSAGE: &str = "Запись изменилась, обновите страницу и повторите";

pub async fn start(pool: &PgPool, user: &CurrentUser, dto: StartTimerDto) -> AppResult<TimeEntry> {
    let timer = dto.validate()?;
    user.ensure_can_act_for(timer.employee_id)?;
    let employee = active_employee(pool, timer.employee_id).await?;

    if let Some(running) = db::find_running_by_employee(pool, employee.id).await? {
        return Err(AppError::conflict(format!(
            "У сотрудника \"{}\" уже запущен таймер по задаче: \"{}\". Завершите текущий таймер перед запуском нового.",
            employee.name, running.task_description
        )));
    }

    db::insert_running(pool, &timer).await.map_err(map_write_error)
}

pub async fn stop(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<TimeEntry> {
    let entry = get_entry(pool, id).await?;
    user.ensure_can_act_for(entry.employee_id)?;

    if entry.status != TimeEntryStatus::Running {
        return Err(AppError::conflict(ALREADY_STOPPED_MESSAGE));
    }

    db::stop(pool, id)
        .await
        .map_err(map_write_error)?
        .ok_or_else(|| AppError::conflict(ALREADY_STOPPED_MESSAGE))
}

pub async fn update(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    dto: UpdateTimeEntryDto,
) -> AppResult<TimeEntry> {
    let changes = dto.validate()?;
    let entry = get_entry(pool, id).await?;
    user.ensure_can_act_for(entry.employee_id)?;
    ensure_time_changes_allowed(entry.status, &changes)?;

    db::update(pool, id, entry.status, &changes)
        .await
        .map_err(map_write_error)?
        .ok_or_else(|| AppError::conflict(ENTRY_CHANGED_MESSAGE))
}

pub async fn create_manual(pool: &PgPool, user: &CurrentUser, dto: ManualEntryDto) -> AppResult<TimeEntry> {
    let entry = dto.validate()?;
    user.ensure_can_act_for(entry.employee_id)?;
    ensure_valid_period(entry.start_time, entry.end_time)?;
    active_employee(pool, entry.employee_id).await?;

    db::insert_completed(pool, &entry).await.map_err(map_write_error)
}

pub async fn active(pool: &PgPool, user: &CurrentUser) -> AppResult<Vec<TimeEntry>> {
    match user.scoped_employee(None)? {
        None => Ok(db::find_all_running(pool).await?),
        Some(own_id) => Ok(db::find_running_by_employee(pool, own_id).await?.into_iter().collect()),
    }
}

pub async fn search(pool: &PgPool, user: &CurrentUser, query: PeriodFilterQuery) -> AppResult<Vec<TimeEntry>> {
    scoped_search(pool, user, query).await.map(|(entries, _)| entries)
}

pub async fn export(pool: &PgPool, user: &CurrentUser, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let (entries, timezone) = scoped_search(pool, user, query).await?;
    Ok(entries_csv(&entries, timezone))
}

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    match db::delete(pool, id).await? {
        true => Ok(()),
        false => Err(AppError::not_found(ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE)),
    }
}

async fn scoped_search(
    pool: &PgPool,
    user: &CurrentUser,
    query: PeriodFilterQuery,
) -> AppResult<(Vec<TimeEntry>, Tz)> {
    let mut filter = query.validate()?;
    filter.employee_id = user.scoped_employee(filter.employee_id)?;
    let entries = db::search(pool, &filter).await?;
    Ok((entries, filter.timezone))
}

async fn get_entry(pool: &PgPool, id: Uuid) -> AppResult<TimeEntry> {
    db::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_MESSAGE))
}

async fn active_employee(pool: &PgPool, id: Uuid) -> AppResult<Employee> {
    let employee = employees::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::validation(EMPLOYEE_NOT_FOUND_MESSAGE))?;
    match employee.is_active {
        true => Ok(employee),
        false => Err(AppError::validation(EMPLOYEE_INACTIVE_MESSAGE)),
    }
}
