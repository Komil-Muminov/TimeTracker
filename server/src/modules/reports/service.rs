use chrono::Duration;
use sqlx::PgPool;

use super::db;
use super::export::{daily_csv, summary_csv};
use super::types::{DailyReportRow, ReportPageQuery, SummaryReport, TimelinePoint};
use crate::error::{AppError, AppResult};
use crate::shared::csv::CsvDocument;
use crate::shared::filter::{PeriodFilter, PeriodFilterQuery};
use crate::shared::pagination::Page;

const MAX_DAILY_RANGE_DAYS: i64 = 366;
const PERIOD_REQUIRED_MESSAGE: &str = "Для детализации по дням укажите начало и конец периода";

pub async fn summary(pool: &PgPool, query: ReportPageQuery) -> AppResult<SummaryReport> {
    let pagination = query.page.validate()?;
    let filter = query.period.validate()?;
    let items = db::summary(pool, &filter, Some(pagination)).await?;
    let totals = db::totals(pool, &filter).await?;
    Ok(SummaryReport { page: pagination.into_page(items, totals.employees_count), totals })
}

pub async fn daily(pool: &PgPool, query: ReportPageQuery) -> AppResult<Page<DailyReportRow>> {
    let pagination = query.page.validate()?;
    let filter = daily_filter(query.period)?;
    let items = db::daily(pool, &filter, Some(pagination)).await?;
    let total = db::daily_count(pool, &filter).await?;
    Ok(pagination.into_page(items, total))
}

pub async fn timeline(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<Vec<TimelinePoint>> {
    let filter = daily_filter(query)?;
    Ok(db::timeline(pool, &filter).await?)
}

pub async fn export_summary(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let filter = query.validate()?;
    Ok(summary_csv(&db::summary(pool, &filter, None).await?))
}

pub async fn export_daily(pool: &PgPool, query: PeriodFilterQuery) -> AppResult<CsvDocument> {
    let filter = daily_filter(query)?;
    Ok(daily_csv(&db::daily(pool, &filter, None).await?))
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
