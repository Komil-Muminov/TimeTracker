use sqlx::PgPool;

use super::db;
use super::types::EmployeeReportSummary;
use crate::error::AppResult;
use crate::shared::filter::PeriodFilterQuery;

pub async fn summary(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<Vec<EmployeeReportSummary>> {
    let filter = query.validate()?;
    Ok(db::summary(pool, &filter).await?)
}
