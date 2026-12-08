use axum::extract::State;
use axum::middleware::from_fn;
use axum::routing::get;
use axum::{Json, Router};

use super::service;
use super::types::EmployeeReportSummary;
use crate::error::AppResult;
use crate::modules::auth::require_admin;
use crate::shared::extract::AppQuery;
use crate::shared::filter::PeriodFilterQuery;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/summary", get(summary_report))
        .route_layer(from_fn(require_admin))
}

async fn summary_report(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<PeriodFilterQuery>,
) -> AppResult<Json<Vec<EmployeeReportSummary>>> {
    Ok(Json(service::summary(&state.db, query).await?))
}
