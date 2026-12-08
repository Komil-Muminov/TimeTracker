use chrono::Duration;
use sqlx::PgPool;

use super::db;
use super::export::{daily_csv, summary_csv};
use super::types::{DailyReportRow, EmployeeReportSummary};
use crate::error::{AppError, AppResult};
use crate::shared::csv::CsvDocument;
use crate::shared::filter::{PeriodFilter, PeriodFilterQuery};

const MAX_DAILY_RANGE_DAYS: i64 = 366;
const PERIOD_REQUIRED_MESSAGE: &str = "Для детализации по дням укажите начало и конец периода";

pub async fn summary(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<Vec<EmployeeReportSummary>> {
    let filter = query.validate()?;
    Ok(db::summary(pool, &filter).await?)
}

pub async fn daily(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<Vec<DailyReportRow>> {
    let filter = daily_filter(query)?;
    Ok(db::daily(pool, &filter).await?)
}

pub async fn export_summary(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let filter = query.validate()?;
    Ok(summary_csv(&db::summary(pool, &filter).await?))
}

pub async fn export_daily(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let filter = daily_filter(query)?;
    Ok(daily_csv(&db::daily(pool, &filter).await?))
}

fn daily_filter(query: PeriodFilterQuery) -> AppResult<PeriodFilter> {
    let filter = query.validate()?;
    let (Some(start), Some(end)) = (filter.start_date, filter.end_date) else {
        return Err(AppError::validation(PERIOD_REQUIRED_MESSAGE));
    };
    match end - start <= Duration::days(MAX_DAILY_RANGE_DAYS) {
        true => Ok(filter),
        false => Err(AppError::validation(format!(
            "Период детализации не может превышать {MAX_DAILY_RANGE_DAYS} дней"
        ))),
    }
}
