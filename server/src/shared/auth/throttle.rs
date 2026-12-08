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

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    const IP: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
    const OTHER_IP: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2));

    #[test]
    fn login_is_blocked_after_limit_case_insensitive() {
        let throttle = LoginThrottle::default();
        for _ in 0..MAX_FAILURES_PER_LOGIN {
            assert!(throttle.ensure_allowed(IP, "Admin").is_ok());
            throttle.register_failure(IP, "admin");
        }
        assert!(throttle.ensure_allowed(IP, "ADMIN").is_err());
        assert!(throttle.ensure_allowed(OTHER_IP, "admin").is_ok());
        assert!(throttle.ensure_allowed(IP, "someone").is_ok());
    }

    #[test]
    fn ip_is_blocked_after_many_logins() {
        let throttle = LoginThrottle::default();
        for attempt in 0..MAX_FAILURES_PER_IP {
            throttle.register_failure(IP, &format!("user{attempt}"));
        }
        assert!(throttle.ensure_allowed(IP, "fresh-login").is_err());
    }

    #[test]
    fn successful_login_resets_counter() {
        let throttle = LoginThrottle::default();
        for _ in 0..MAX_FAILURES_PER_LOGIN - 1 {
            throttle.register_failure(IP, "admin");
        }
        throttle.reset(IP, "admin");
        throttle.register_failure(IP, "admin");
        assert!(throttle.ensure_allowed(IP, "admin").is_ok());
    }
}
