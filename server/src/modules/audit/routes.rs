use axum::extract::State;
use axum::middleware::from_fn;
use axum::routing::get;
use axum::{Json, Router};

use super::service;
use super::types::{AuditRecord, AuditSearchQuery};
use crate::error::AppResult;
use crate::modules::auth::require_admin;
use crate::shared::extract::AppQuery;
use crate::shared::pagination::Page;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_audit))
        .route_layer(from_fn(require_admin))
}

async fn search_audit(
    State(state): State<AppState>,
    AppQuery(query): AppQuery<AuditSearchQuery>,
) -> AppResult<Json<Page<AuditRecord>>> {
    Ok(Json(service::search(&state.db, query).await?))
}
