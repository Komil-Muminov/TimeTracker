use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use uuid::Uuid;

use super::service;
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry};
use crate::error::AppResult;
use crate::shared::extract::{AppJson, AppPath, AppQuery};
use crate::shared::filter::PeriodFilterQuery;
use crate::shared::types::SuccessResponse;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_entries))
        .route("/active", get(active_timers))
        .route("/start", post(start_timer))
        .route("/stop/{id}", patch(stop_timer))
        .route("/manual-create", post(create_manual_entry))
        .route("/delete/{id}", delete(delete_entry))
}

async fn search_entries(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<Json<Vec<TimeEntry>>> {
    Ok(Json(service::search(&state.db, query).await?))
}

async fn active_timers(State(state): State<AppState>) -> AppResult<Json<Vec<TimeEntry>>> {
    Ok(Json(service::active(&state.db).await?))
}

async fn start_timer(
    State(state): State<AppState>,
    AppJson(dto): AppJson<StartTimerDto>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = service::start(&state.db, dto).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

async fn stop_timer(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<TimeEntry>> {
    Ok(Json(service::stop(&state.db, id).await?))
}

async fn create_manual_entry(
    State(state): State<AppState>,
    AppJson(dto): AppJson<ManualEntryDto>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = service::create_manual(&state.db, dto).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

async fn delete_entry(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<SuccessResponse>> {
    service::delete(&state.db, id).await?;
    Ok(Json(SuccessResponse::ok()))
}
