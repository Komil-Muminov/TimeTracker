use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;
const INVALID_PAGE_MESSAGE: &str = "Номер страницы должен быть целым числом от 1";
const INVALID_PAGE_SIZE_MESSAGE: &str = "Размер страницы должен быть от 1 до 100";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageQuery {
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub page_size: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagination {
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

impl PageQuery {
    pub fn validate(self) -> AppResult<Pagination> {
        let page = parse_number(self.page, DEFAULT_PAGE, INVALID_PAGE_MESSAGE)?;
        let page_size = parse_number(self.page_size, DEFAULT_PAGE_SIZE, INVALID_PAGE_SIZE_MESSAGE)?;
        if page < 1 {
            return Err(AppError::validation(INVALID_PAGE_MESSAGE));
        }
        match (1..=MAX_PAGE_SIZE).contains(&page_size) {
            true => Ok(Pagination { page, page_size }),
            false => Err(AppError::validation(INVALID_PAGE_SIZE_MESSAGE)),
        }
    }
}

impl Pagination {
    pub fn limit(&self) -> i64 {
        self.page_size
    }

    pub fn offset(&self) -> i64 {
        (self.page - 1).saturating_mul(self.page_size)
    }

    pub fn into_page<T>(self, items: Vec<T>, total: i64) -> Page<T> {
        Page { items, total, page: self.page, page_size: self.page_size }
    }
}

fn parse_number(raw: Option<String>, default: i64, message: &str) -> AppResult<i64> {
    match raw.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty()) {
        None => Ok(default),
        Some(value) => value.parse().map_err(|_| AppError::validation(message)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(page: Option<&str>, page_size: Option<&str>) -> PageQuery {
        PageQuery { page: page.map(str::to_owned), page_size: page_size.map(str::to_owned) }
    }

    #[test]
    fn defaults_are_applied() {
        assert_eq!(query(None, Some(" ")).validate().ok(), Some(Pagination { page: 1, page_size: 20 }));
    }

    #[test]
    fn offset_is_calculated_from_page() {
        let pagination = Pagination { page: 3, page_size: 25 };
        assert_eq!((pagination.limit(), pagination.offset()), (25, 50));
    }

    #[test]
    fn invalid_values_are_rejected() {
        for (page, size) in [("0", "20"), ("-1", "20"), ("abc", "20"), ("1", "0"), ("1", "101"), ("1", "1.5")] {
            assert!(query(Some(page), Some(size)).validate().is_err(), "{page}/{size}");
        }
    }
}
