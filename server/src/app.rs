use axum::Router;
use axum::http::header::{CONTENT_TYPE, InvalidHeaderValue};
use axum::http::{HeaderValue, Method};
use axum::middleware::from_fn_with_state;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::AppConfig;
use crate::error::AppError;
use crate::modules::{audit, auth, employees, reports, time_entries};
use crate::state::AppState;

const ROUTE_NOT_FOUND_MESSAGE: &str = "Маршрут не найден";

pub fn build_router(state: AppState, config: &AppConfig) -> Result<Router, InvalidHeaderValue> {
    let cors = CorsLayer::new()
        .allow_origin(config.cors_origin.parse::<HeaderValue>()?)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([CONTENT_TYPE])
        .allow_credentials(true);

    let protected = Router::new()
        .nest("/auth", auth::protected_router())
        .nest("/employees", employees::router())
        .nest("/time-entries", time_entries::router())
        .nest("/reports", reports::router())
        .nest("/audit", audit::router())
        .route_layer(from_fn_with_state(state.clone(), auth::auth_middleware));

    let api = Router::new()
        .nest("/auth", auth::public_router())
        .merge(protected);

    Ok(Router::new()
        .nest("/api", api)
        .fallback(route_not_found)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state))
}

async fn route_not_found() -> AppError {
    AppError::not_found(ROUTE_NOT_FOUND_MESSAGE)
}
