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

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn duration_is_formatted_as_hours_and_minutes() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(59), "0:00");
        assert_eq!(format_duration(3_660), "1:01");
        assert_eq!(format_duration(90_000), "25:00");
        assert_eq!(format_duration(-10), "0:00");
    }

    #[test]
    fn cells_with_separator_or_quotes_are_quoted() {
        assert_eq!(escape_cell("просто текст"), "просто текст");
        assert_eq!(escape_cell("a;b"), "\"a;b\"");
        assert_eq!(escape_cell("сказал \"да\""), "\"сказал \"\"да\"\"\"");
        assert_eq!(escape_cell("две\nстроки"), "\"две\nстроки\"");
    }

    #[test]
    fn formula_injection_is_neutralized() {
        for raw in ["=1+1", "+7", "-2", "@cmd"] {
            assert_eq!(escape_cell(raw), format!("'{raw}"));
        }
    }

    #[test]
    fn date_time_is_converted_to_timezone() {
        let value = Utc.with_ymd_and_hms(2026, 11, 10, 22, 30, 0).single().unwrap_or_default();
        assert_eq!(format_date_time(value, Tz::UTC), "10.11.2026 22:30");
        assert_eq!(format_date_time(value, Tz::Asia__Dushanbe), "11.11.2026 03:30");
    }

    #[test]
    fn document_starts_with_bom_and_uses_crlf() {
        let mut document = CsvDocument::new("file.csv", &["А", "Б"]);
        document.push_row(["1".to_owned(), "2".to_owned()]);
        assert_eq!(document.content, "\u{FEFF}А;Б\r\n1;2\r\n");
    }
}
