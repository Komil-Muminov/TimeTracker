use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use super::types::{CurrentUser, FORBIDDEN_MESSAGE, UNAUTHORIZED_MESSAGE, UserRole};
use crate::error::{AppError, AppResult};

impl CurrentUser {
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }

    pub fn scoped_employee(&self, requested: Option<Uuid>) -> AppResult<Option<Uuid>> {
        match self.role {
            UserRole::Admin => Ok(requested),
            UserRole::Employee => {
                let own = self.own_employee_id()?;
                match requested {
                    Some(id) if id != own => Err(AppError::forbidden(FORBIDDEN_MESSAGE)),
                    _ => Ok(Some(own)),
                }
            }
        }
    }

    pub fn ensure_can_act_for(&self, employee_id: Uuid) -> AppResult<()> {
        self.scoped_employee(Some(employee_id)).map(|_| ())
    }

    fn own_employee_id(&self) -> AppResult<Uuid> {
        self.employee_id.ok_or_else(|| AppError::forbidden(FORBIDDEN_MESSAGE))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<CurrentUser>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized(UNAUTHORIZED_MESSAGE))
    }
}
