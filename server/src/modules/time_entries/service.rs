use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry, TimeEntryChanges, TimeEntryStatus, UpdateTimeEntryDto};
use crate::error::{AppError, AppResult};
use crate::modules::auth::CurrentUser;
use crate::modules::employees;
use crate::shared::filter::PeriodFilterQuery;

const EMPLOYEE_NOT_FOUND_MESSAGE: &str = "Указанный сотрудник не существует";
const ENTRY_NOT_FOUND_MESSAGE: &str = "Запись таймера не найдена";
const ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE: &str = "Запись не найдена для удаления";
const ALREADY_STOPPED_MESSAGE: &str = "Этот таймер уже был остановлен ранее";
const RUNNING_TIME_LOCKED_MESSAGE: &str = "У активного таймера можно изменить только описание задачи";
const COMPLETED_TIME_REQUIRED_MESSAGE: &str = "Укажите время начала и окончания";
const END_BEFORE_START_MESSAGE: &str = "Время окончания должно быть позже времени начала";
const ENTRY_CHANGED_MESSAGE: &str = "Запись изменилась, обновите страницу и повторите";
const ALREADY_RUNNING_MESSAGE: &str = "У сотрудника уже запущен таймер. Завершите текущий таймер перед запуском нового.";

pub async fn start(pool: &PgPool, user: &CurrentUser, dto: StartTimerDto) -> AppResult<TimeEntry> {
    let timer = dto.validate()?;
    user.ensure_can_act_for(timer.employee_id)?;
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

pub async fn stop(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<TimeEntry> {
    let entry = db::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_MESSAGE))?;
    user.ensure_can_act_for(entry.employee_id)?;

    if entry.status != TimeEntryStatus::Running {
        return Err(AppError::conflict(ALREADY_STOPPED_MESSAGE));
    }

    db::stop(pool, id)
        .await?
        .ok_or_else(|| AppError::conflict(ALREADY_STOPPED_MESSAGE))
}

pub async fn update(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    dto: UpdateTimeEntryDto,
) -> AppResult<TimeEntry> {
    let changes = dto.validate()?;
    let entry = db::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_MESSAGE))?;
    user.ensure_can_act_for(entry.employee_id)?;
    ensure_time_changes_allowed(entry.status, &changes)?;

    db::update(pool, id, entry.status, &changes)
        .await?
        .ok_or_else(|| AppError::conflict(ENTRY_CHANGED_MESSAGE))
}

fn ensure_time_changes_allowed(status: TimeEntryStatus, changes: &TimeEntryChanges) -> AppResult<()> {
    match (status, changes.start_time, changes.end_time) {
        (TimeEntryStatus::Running, None, None) => Ok(()),
        (TimeEntryStatus::Running, _, _) => Err(AppError::validation(RUNNING_TIME_LOCKED_MESSAGE)),
        (TimeEntryStatus::Completed, Some(start), Some(end)) if end > start => Ok(()),
        (TimeEntryStatus::Completed, Some(_), Some(_)) => Err(AppError::validation(END_BEFORE_START_MESSAGE)),
        (TimeEntryStatus::Completed, _, _) => Err(AppError::validation(COMPLETED_TIME_REQUIRED_MESSAGE)),
    }
}

pub async fn create_manual(pool: &PgPool, user: &CurrentUser, dto: ManualEntryDto) -> AppResult<TimeEntry> {
    let entry = dto.validate()?;
    user.ensure_can_act_for(entry.employee_id)?;
    employees::find_by_id(pool, entry.employee_id)
        .await?
        .ok_or_else(|| AppError::validation(EMPLOYEE_NOT_FOUND_MESSAGE))?;

    Ok(db::insert_completed(pool, &entry).await?)
}

pub async fn active(pool: &PgPool, user: &CurrentUser) -> AppResult<Vec<TimeEntry>> {
    match user.scoped_employee(None)? {
        None => Ok(db::find_all_running(pool).await?),
        Some(own_id) => Ok(db::find_running_by_employee(pool, own_id).await?.into_iter().collect()),
    }
}

pub async fn search(pool: &PgPool, user: &CurrentUser, query: PeriodFilterQuery) -> AppResult<Vec<TimeEntry>> {
    let mut filter = query.validate()?;
    filter.employee_id = user.scoped_employee(filter.employee_id)?;
    Ok(db::search(pool, &filter).await?)
}

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    match db::delete(pool, id).await? {
        true => Ok(()),
        false => Err(AppError::not_found(ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE)),
    }
}
