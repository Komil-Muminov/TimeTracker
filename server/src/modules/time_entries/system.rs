use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::audit::as_running;
use super::db;
use crate::error::AppResult;
use crate::modules::audit::{self, Actor, AuditAction};

pub async fn stop_running_for_employee(conn: &mut PgConnection, employee_id: Uuid, actor: &Actor) -> AppResult<()> {
    let stopped = db::stop_running_for_employee(&mut *conn, employee_id).await?;
    record_stopped(conn, &stopped, actor, AuditAction::Stop).await
}

pub async fn run_auto_stop(pool: &PgPool, max_timer_hours: i32) -> AppResult<usize> {
    let mut tx = pool.begin().await?;
    let stopped = db::auto_stop_stale(&mut *tx, max_timer_hours).await?;
    record_stopped(&mut tx, &stopped, &Actor::system(), AuditAction::AutoStop).await?;
    tx.commit().await?;
    Ok(stopped.len())
}

async fn record_stopped(conn: &mut PgConnection, ids: &[Uuid], actor: &Actor, action: AuditAction) -> AppResult<()> {
    for id in ids {
        if let Some(entry) = db::find_by_id(&mut *conn, *id).await? {
            let changes = audit::changes(Some(&as_running(&entry)), Some(&entry));
            audit::record(&mut *conn, actor, action, &entry, changes).await?;
        }
    }
    Ok(())
}
