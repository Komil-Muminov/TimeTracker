use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::error::{AppError, AppResult};

const WINDOW: Duration = Duration::from_secs(15 * 60);
const MAX_FAILURES_PER_LOGIN: u32 = 5;
const MAX_FAILURES_PER_IP: u32 = 20;
const PRUNE_THRESHOLD: usize = 10_000;
const SECONDS_IN_MINUTE: u64 = 60;

struct FailureWindow {
    failures: u32,
    started_at: Instant,
}

#[derive(Default)]
pub struct LoginThrottle {
    windows: Mutex<HashMap<String, FailureWindow>>,
}

impl LoginThrottle {
    pub fn ensure_allowed(&self, ip: IpAddr, login: &str) -> AppResult<()> {
        let now = Instant::now();
        let mut windows = self.lock();
        let retry_after = [
            (login_key(ip, login), MAX_FAILURES_PER_LOGIN),
            (ip_key(ip), MAX_FAILURES_PER_IP),
        ]
        .into_iter()
        .filter_map(|(key, limit)| {
            let window = windows.get(&key)?;
            let elapsed = now.duration_since(window.started_at);
            (elapsed < WINDOW && window.failures >= limit).then(|| WINDOW - elapsed)
        })
        .max();

        if windows.len() > PRUNE_THRESHOLD {
            windows.retain(|_, window| now.duration_since(window.started_at) < WINDOW);
        }

        match retry_after {
            None => Ok(()),
            Some(wait) => Err(AppError::too_many_requests(format!(
                "Слишком много попыток входа. Повторите через {} мин.",
                wait.as_secs().div_ceil(SECONDS_IN_MINUTE).max(1)
            ))),
        }
    }

    pub fn register_failure(&self, ip: IpAddr, login: &str) {
        let now = Instant::now();
        let mut windows = self.lock();
        for key in [login_key(ip, login), ip_key(ip)] {
            let window = windows.entry(key).or_insert(FailureWindow {
                failures: 0,
                started_at: now,
            });
            if now.duration_since(window.started_at) >= WINDOW {
                window.failures = 0;
                window.started_at = now;
            }
            window.failures += 1;
        }
    }

    pub fn reset(&self, ip: IpAddr, login: &str) {
        self.lock().remove(&login_key(ip, login));
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, FailureWindow>> {
        self.windows.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn login_key(ip: IpAddr, login: &str) -> String {
    format!("{ip}|{}", login.to_lowercase())
}

fn ip_key(ip: IpAddr) -> String {
    ip.to_string()
}
