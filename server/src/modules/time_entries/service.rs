use sqlx::PgPool;
use uuid::Uuid;

use super::db;
use super::queries::{active_employee, get_entry};
use super::rules::{ensure_time_changes_allowed, ensure_valid_period, map_write_error};
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry, TimeEntryStatus, UpdateTimeEntryDto};
use crate::error::{AppError, AppResult};
use crate::modules::audit::{self, Actor, AuditAction};
use crate::modules::auth::CurrentUser;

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

    let mut tx = pool.begin().await?;
    let entry = db::insert_running(&mut *tx, &timer).await.map_err(map_write_error)?;
    let changes = audit::changes(None, Some(&entry));
    audit::record(&mut *tx, &Actor::user(user), AuditAction::Start, &entry, changes).await?;
    tx.commit().await?;
    Ok(entry)
}

pub async fn stop(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<TimeEntry> {
    let before = get_entry(pool, id).await?;
    user.ensure_can_act_for(before.employee_id)?;

    if before.status != TimeEntryStatus::Running {
        return Err(AppError::conflict(ALREADY_STOPPED_MESSAGE));
    }

    let mut tx = pool.begin().await?;
    let entry = db::stop(&mut *tx, id)
        .await
        .map_err(map_write_error)?
        .ok_or_else(|| AppError::conflict(ALREADY_STOPPED_MESSAGE))?;
    let changes = audit::changes(Some(&before), Some(&entry));
    audit::record(&mut *tx, &Actor::user(user), AuditAction::Stop, &entry, changes).await?;
    tx.commit().await?;
    Ok(entry)
}

pub async fn update(
    pool: &PgPool,
    user: &CurrentUser,
    id: Uuid,
    dto: UpdateTimeEntryDto,
) -> AppResult<TimeEntry> {
    let changes = dto.validate()?;
    let before = get_entry(pool, id).await?;
    user.ensure_can_act_for(before.employee_id)?;
    ensure_time_changes_allowed(before.status, &changes)?;

    let mut tx = pool.begin().await?;
    let entry = db::update(&mut *tx, id, before.status, &changes)
        .await
        .map_err(map_write_error)?
        .ok_or_else(|| AppError::conflict(ENTRY_CHANGED_MESSAGE))?;
    let diff = audit::changes(Some(&before), Some(&entry));
    audit::record(&mut *tx, &Actor::user(user), AuditAction::Update, &entry, diff).await?;
    tx.commit().await?;
    Ok(entry)
}

pub async fn create_manual(pool: &PgPool, user: &CurrentUser, dto: ManualEntryDto) -> AppResult<TimeEntry> {
    let new_entry = dto.validate()?;
    user.ensure_can_act_for(new_entry.employee_id)?;
    ensure_valid_period(new_entry.start_time, new_entry.end_time)?;
    active_employee(pool, new_entry.employee_id).await?;

    let mut tx = pool.begin().await?;
    let entry = db::insert_completed(&mut *tx, &new_entry).await.map_err(map_write_error)?;
    let changes = audit::changes(None, Some(&entry));
    audit::record(&mut *tx, &Actor::user(user), AuditAction::Create, &entry, changes).await?;
    tx.commit().await?;
    Ok(entry)
}

pub async fn delete(pool: &PgPool, user: &CurrentUser, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let before = db::find_by_id(&mut *tx, id)
        .await?
        .ok_or_else(|| AppError::not_found(ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE))?;
    if !db::delete(&mut *tx, id).await? {
        return Err(AppError::not_found(ENTRY_NOT_FOUND_FOR_DELETE_MESSAGE));
    }
    let changes = audit::changes(Some(&before), None);
    audit::record(&mut *tx, &Actor::user(user), AuditAction::Delete, &before, changes).await?;
    tx.commit().await?;
    Ok(())
}
