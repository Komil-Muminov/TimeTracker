use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use uuid::Uuid;

use super::service;
use super::types::{CreateEmployeeDto, Employee};
use crate::error::AppResult;
use crate::shared::extract::{AppJson, AppPath};
use crate::shared::types::SuccessResponse;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_employees))
        .route("/create", post(create_employee))
        .route("/delete/{id}", delete(delete_employee))
}

async fn search_employees(State(state): State<AppState>) -> AppResult<Json<Vec<Employee>>> {
    Ok(Json(service::search(&state.db).await?))
}

async fn create_employee(
    State(state): State<AppState>,
    AppJson(dto): AppJson<CreateEmployeeDto>,
) -> AppResult<(StatusCode, Json<Employee>)> {
    let employee = service::create(&state.db, dto).await?;
    Ok((StatusCode::CREATED, Json(employee)))
}

async fn delete_employee(
    State(state): State<AppState>,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<SuccessResponse>> {
    service::delete(&state.db, id).await?;
    Ok(Json(SuccessResponse::ok()))
}
