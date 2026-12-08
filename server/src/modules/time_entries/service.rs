use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry, TimeEntryStatus};
use crate::error::{AppError, AppResult};
use crate::modules::employees;
use crate::shared::filter::PeriodFilterQuery;

const EMPLOYEE_NOT_FOUND_MESSAGE: &str = "Указанный сотрудник не существует";
const ENTRY_NOT_FOUND_MESSAGE: &str = "Запись таймера не найдена";
const ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE: &str = "Запись не найдена для удаления";
const ALREADY_STOPPED_MESSAGE: &str = "Этот таймер уже был остановлен ранее";
const ALREADY_RUNNING_MESSAGE: &str = "У сотрудника уже запущен таймер. Завершите текущий таймер перед запуском нового.";

pub async fn start(pool: &PgPool, dto: StartTimerDto) -> AppResult<TimeEntry> {
    let timer = dto.validate()?;
    let employee = employees::find_by_id(pool, timer.employee_id)
        .await?
        .ok_or_else(|| AppError::validation(EMPLOYEE_NOT_FOUND_MESSAGE))?;

    if let Some(running) = db::find_running_by_employee(pool, employee.id).await? {
        return Err(AppError::conflict(format!(
            "У сотрудника \"{}\" уже запущен таймер по задаче: \"{}\". Завершите текущий таймер перед запуском нового.",
            employee.name, running.task_description
        )));
    }

    db::insert_running(pool, &timer).await.map_err(|err| {
        let app_error = AppError::from(err);
        match app_error.is_unique_violation() {
            true => AppError::conflict(ALREADY_RUNNING_MESSAGE),
            false => app_error,
        }
    })
}

pub async fn stop(pool: &PgPool, id: Uuid) -> AppResult<TimeEntry> {
    let entry = db::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_MESSAGE))?;

    if entry.status != TimeEntryStatus::Running {
        return Err(AppError::conflict(ALREADY_STOPPED_MESSAGE));
    }

    db::stop(pool, id)
        .await?
        .ok_or_else(|| AppError::conflict(ALREADY_STOPPED_MESSAGE))
}

pub async fn create_manual(pool: &PgPool, dto: ManualEntryDto) -> AppResult<TimeEntry> {
    let entry = dto.validate()?;
    employees::find_by_id(pool, entry.employee_id)
        .await?
        .ok_or_else(|| AppError::validation(EMPLOYEE_NOT_FOUND_MESSAGE))?;

    Ok(db::insert_completed(pool, &entry).await?)
}

pub async fn active(pool: &PgPool) -> AppResult<Vec<TimeEntry>> {
    Ok(db::find_all_running(pool).await?)
}

pub async fn search(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<Vec<TimeEntry>> {
    let filter = query.validate()?;
    Ok(db::search(pool, &filter).await?)
}

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    match db::delete(pool, id).await? {
        true => Ok(()),
        false => Err(AppError::not_found(ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE)),
    }
}
