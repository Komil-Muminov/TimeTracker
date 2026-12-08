use std::time::Duration;

use sqlx::PgPool;
use tokio::time::MissedTickBehavior;

use super::system::run_auto_stop;

const AUTO_STOP_INTERVAL: Duration = Duration::from_secs(5 * 60);

pub fn spawn_auto_stop(pool: PgPool, max_timer_hours: i32) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(AUTO_STOP_INTERVAL);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            match run_auto_stop(&pool, max_timer_hours).await {
                Ok(0) => {}
                Ok(stopped) => tracing::info!(stopped, max_timer_hours, "остановлены забытые таймеры"),
                Err(err) => tracing::error!(error = %err, "сбой автостопа таймеров"),
            }
        }
    });
}
