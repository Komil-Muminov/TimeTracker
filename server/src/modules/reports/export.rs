use super::types::{DailyReportRow, EmployeeReportSummary};
use crate::shared::csv::{CsvDocument, format_duration};

const SUMMARY_FILENAME: &str = "report-summary.csv";
const DAILY_FILENAME: &str = "report-daily.csv";
const DAY_FORMAT: &str = "%d.%m.%Y";
const SUMMARY_HEADERS: [&str; 7] = [
    "Сотрудник",
    "Должность",
    "Отдел",
    "Часы (ч:мм)",
    "Секунды",
    "Завершённых задач",
    "Статус",
];
const DAILY_HEADERS: [&str; 5] = ["Дата", "Сотрудник", "Часы (ч:мм)", "Секунды", "Записей"];

pub fn summary_csv(rows: &[EmployeeReportSummary]) -> CsvDocument {
    let mut document = CsvDocument::new(SUMMARY_FILENAME, &SUMMARY_HEADERS);
    for row in rows {
        document.push_row([
            row.employee_name.clone(),
            row.position.clone(),
            row.department.clone(),
            format_duration(row.total_duration_seconds),
            row.total_duration_seconds.to_string(),
            row.completed_tasks_count.to_string(),
            activity_label(row.is_active).to_owned(),
        ]);
    }
    document
}

pub fn daily_csv(rows: &[DailyReportRow]) -> CsvDocument {
    let mut document = CsvDocument::new(DAILY_FILENAME, &DAILY_HEADERS);
    for row in rows {
        document.push_row([
            row.day.format(DAY_FORMAT).to_string(),
            row.employee_name.clone(),
            format_duration(row.total_duration_seconds),
            row.total_duration_seconds.to_string(),
            row.entries_count.to_string(),
        ]);
    }
    document
}

fn activity_label(is_active: bool) -> &'static str {
    match is_active {
        true => "Активен",
        false => "Деактивирован",
    }
}
