use axum::extract::State;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use uuid::Uuid;

use super::service;
use super::types::{Employee, EmployeeDto, EmployeeOption, EmployeeOptionsQuery, EmployeeSearchQuery};
use crate::error::AppResult;
use crate::modules::audit::Actor;
use crate::modules::auth::{CurrentUser, require_admin};
use crate::shared::extract::{AppJson, AppPath, AppQuery};
use crate::shared::pagination::Page;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/create", post(create_employee))
        .route("/update/{id}", patch(update_employee))
        .route("/deactivate/{id}", patch(deactivate_employee))
        .route("/activate/{id}", patch(activate_employee))
        .route_layer(from_fn(require_admin))
        .route("/search", get(search_employees))
        .route("/options", get(employee_options))
}

async fn search_employees(
    State(state): State<AppState>,
    user: CurrentUser,
    AppQuery(query): AppQuery<EmployeeSearchQuery>,
) -> AppResult<Json<Page<Employee>>> {
    Ok(Json(service::search(&state.db, &user, query).await?))
}

async fn employee_options(
    State(state): State<AppState>,
    user: CurrentUser,
    AppQuery(query): AppQuery<EmployeeOptionsQuery>,
) -> AppResult<Json<Vec<EmployeeOption>>> {
    Ok(Json(service::options(&state.db, &user, query).await?))
}

async fn create_employee(
    State(state): State<AppState>,
    user: CurrentUser,
    AppJson(dto): AppJson<EmployeeDto>,
) -> AppResult<(StatusCode, Json<Employee>)> {
    let employee = service::create(&state.db, &Actor::user(&user), dto).await?;
    Ok((StatusCode::CREATED, Json(employee)))
}

async fn update_employee(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
    AppJson(dto): AppJson<EmployeeDto>,
) -> AppResult<Json<Employee>> {
    Ok(Json(service::update(&state.db, &Actor::user(&user), id, dto).await?))
}

async fn deactivate_employee(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<Employee>> {
    Ok(Json(service::deactivate(&state.db, &Actor::user(&user), id).await?))
}

async fn activate_employee(
    State(state): State<AppState>,
    user: CurrentUser,
    AppPath(id): AppPath<Uuid>,
) -> AppResult<Json<Employee>> {
    Ok(Json(service::activate(&state.db, &Actor::user(&user), id).await?))
}
