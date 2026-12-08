use axum::extract::State;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use uuid::Uuid;

use super::{queries, service};
use super::types::{ManualEntryDto, StartTimerDto, TimeEntry, TimeEntrySearchQuery, UpdateTimeEntryDto};
use crate::error::AppResult;
use crate::modules::auth::{CurrentUser, require_admin};
use crate::shared::csv::CsvDocument;
use crate::shared::extract::{AppJson, AppPath, AppQuery};
use crate::shared::filter::PeriodFilterQuery;
use crate::shared::pagination::Page;
use crate::shared::types::SuccessResponse;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/delete/{id}", delete(delete_entry))
        .route_layer(from_fn(require_admin))
        .route("/search", get(search_entries))
        .route("/export", get(export_entries))
        .route("/active", get(active_timers))
        .route("/start", post(start_timer))
        .route("/stop/{id}", patch(stop_timer))
        .route("/manual-create", post(create_manual_entry))
        .route("/update/{id}", patch(update_entry))
}

async fn search_entries(
    State(state): State<AppState>,
    user: CurrentUser,
    AppQuery(query): AppQuery<TimeEntrySearchQuery>,
) -> AppResult<Json<Page<TimeEntry>>> {
    Ok(Json(queries::search(&state.db, &user, query).await?))
}

async fn export_entries(
    State(state): State<AppState>,
    user: CurrentUser,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<CsvDocument> {
    queries::export(&state.db, &user, query).await
}

async fn active_timers(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<Vec<TimeEntry>>> {
    Ok(Json(queries::active(&state.db, &user).await?))
}

async fn start_timer(
    State(state): State<AppState>,
    user: CurrentUser,
    AppJson(dto): AppJson<StartTimerDto>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = service::start(&state.db, &user, dto).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

async fn stop_timer(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<TimeEntry>> {
    Ok(Json(service::stop(&state.db, &user, id).await?))
}

async fn create_manual_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    AppJson(dto): AppJson<ManualEntryDto>,
) -> AppResult<(StatusCode, Json<TimeEntry>)> {
    let entry = service::create_manual(&state.db, &user, dto).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

async fn update_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
    AppJson(dto): AppJson<UpdateTimeEntryDto>,
) -> AppResult<Json<TimeEntry>> {
    Ok(Json(service::update(&state.db, &user, id, dto).await?))
}

async fn delete_entry(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<SuccessResponse>> {
    service::delete(&state.db, &user, id).await?;
    Ok(Json(SuccessResponse::ok()))
}
