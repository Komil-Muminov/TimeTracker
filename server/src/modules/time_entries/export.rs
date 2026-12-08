use chrono_tz::Tz;

use super::types::{TimeEntry, TimeEntryStatus};
use crate::shared::csv::{CsvDocument, format_date_time, format_duration};

const FILENAME: &str = "time-entries.csv";
const HEADERS: [&str; 8] = [
    "Сотрудник",
    "Задача",
    "Начало",
    "Окончание",
    "Длительность (ч:мм)",
    "Длительность (сек)",
    "Статус",
    "Автостоп",
];

pub fn entries_csv(entries: &[TimeEntry], timezone: Tz) -> CsvDocument {
    let mut document = CsvDocument::new(FILENAME, &HEADERS);
    for entry in entries {
        document.push_row([
            entry.employee_name.clone(),
            entry.task_description.clone(),
            format_date_time(entry.start_time, timezone),
            entry.end_time.map(|end| format_date_time(end, timezone)).unwrap_or_default(),
            format_duration(entry.duration_seconds),
            entry.duration_seconds.to_string(),
            status_label(entry.status).to_owned(),
            yes_no(entry.auto_stopped).to_owned(),
        ]);
    }
    document
}

fn status_label(status: TimeEntryStatus) -> &'static str {
    match status {
        TimeEntryStatus::Running => "В процессе",
        TimeEntryStatus::Completed => "Завершено",
    }
}

fn yes_no(value: bool) -> &'static str {
    match value {
        true => "да",
        false => "нет",
    }
}
