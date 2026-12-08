use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;

const UTF8_BOM: &str = "\u{FEFF}";
const SEPARATOR: char = ';';
const LINE_BREAK: &str = "\r\n";
const CSV_CONTENT_TYPE: &str = "text/csv; charset=utf-8";
const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];
const DATE_TIME_FORMAT: &str = "%d.%m.%Y %H:%M";
const SECONDS_IN_MINUTE: i64 = 60;
const SECONDS_IN_HOUR: i64 = 3600;

pub struct CsvDocument {
    filename: String,
    content: String,
}

impl CsvDocument {
    pub fn new(filename: impl Into<String>, headers: &[&str]) -> Self {
        let mut document = Self {
            filename: filename.into(),
            content: UTF8_BOM.to_owned(),
        };
        document.push_row(headers.iter().map(|header| (*header).to_owned()));
        document
    }

    pub fn push_row(&mut self, cells: impl IntoIterator<Item = String>) {
        let line = cells
            .into_iter()
            .map(|cell| escape_cell(&cell))
            .collect::<Vec<_>>()
            .join(&SEPARATOR.to_string());
        self.content.push_str(&line);
        self.content.push_str(LINE_BREAK);
    }
}

impl IntoResponse for CsvDocument {
    fn into_response(self) -> Response {
        let disposition = format!("attachment; filename=\"{}\"", self.filename);
        ([(CONTENT_TYPE, CSV_CONTENT_TYPE.to_owned()), (CONTENT_DISPOSITION, disposition)], self.content)
            .into_response()
    }
}

pub fn format_date_time(value: DateTime<Utc>, timezone: Tz) -> String {
    value.with_timezone(&timezone).format(DATE_TIME_FORMAT).to_string()
}

pub fn format_duration(total_seconds: i64) -> String {
    let safe_seconds = total_seconds.max(0);
    format!(
        "{}:{:02}",
        safe_seconds / SECONDS_IN_HOUR,
        (safe_seconds % SECONDS_IN_HOUR) / SECONDS_IN_MINUTE
    )
}

fn escape_cell(raw: &str) -> String {
    let protected = match raw.starts_with(FORMULA_PREFIXES) {
        true => format!("'{raw}"),
        false => raw.to_owned(),
    };
    let needs_quotes = protected.contains([SEPARATOR, '"', '\n', '\r']);
    match needs_quotes {
        true => format!("\"{}\"", protected.replace('"', "\"\"")),
        false => protected,
    }
}
