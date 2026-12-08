use axum_extra::extract::cookie::{Cookie, SameSite};
use chrono::Duration;

pub const SESSION_COOKIE: &str = "tt_session";
const COOKIE_PATH: &str = "/api";

pub fn session_cookie(token: String, ttl: Duration, secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token))
        .path(COOKIE_PATH)
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .max_age(time_duration(ttl))
        .build()
}

pub fn expired_session_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, ""))
        .path(COOKIE_PATH)
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .max_age(time_duration(Duration::zero()))
        .build()
}

fn time_duration(ttl: Duration) -> time::Duration {
    time::Duration::seconds(ttl.num_seconds())
}
