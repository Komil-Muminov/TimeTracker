use axum::extract::State;
use axum::middleware::from_fn;
use axum::routing::get;
use axum::{Json, Router};

use super::service;
use super::types::{DailyReportRow, ReportPageQuery, SummaryReport, TimelinePoint};
use crate::error::AppResult;
use crate::modules::auth::require_admin;
use crate::shared::csv::CsvDocument;
use crate::shared::extract::AppQuery;
use crate::shared::filter::PeriodFilterQuery;
use crate::shared::pagination::Page;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/summary", get(summary_report))
        .route("/daily", get(daily_report))
        .route("/timeline", get(timeline_report))
        .route("/export-summary", get(export_summary))
        .route("/export-daily", get(export_daily))
        .route_layer(from_fn(require_admin))
}

async fn summary_report(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<ReportPageQuery>,
) -> AppResult<Json<SummaryReport>> {
    Ok(Json(service::summary(&state.db, query).await?))
}

async fn daily_report(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<ReportPageQuery>,
) -> AppResult<Json<Page<DailyReportRow>>> {
    Ok(Json(service::daily(&state.db, query).await?))
}

async fn timeline_report(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<Json<Vec<TimelinePoint>>> {
    Ok(Json(service::timeline(&state.db, query).await?))
}

async fn export_summary(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<CsvDocument> {
    service::export_summary(&state.db, query).await
}

async fn export_daily(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<CsvDocument> {
    service::export_daily(&state.db, query).await
}
