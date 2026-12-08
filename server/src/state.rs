use std::sync::Arc;

use sqlx::PgPool;

use crate::shared::auth::AuthSettings;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub auth: Arc<AuthSettings>,
}
