use serde::Deserialize;

use crate::error::{AppError, AppResult};

const INVALID_SORT_ORDER_MESSAGE: &str = "Направление сортировки должно быть asc или desc";
const INVALID_SORT_KEY_MESSAGE: &str = "Сортировка по этому полю недоступна";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

pub trait SortKey: Sized + Copy + 'static {
    const DEFAULT: Self;
    const DEFAULT_ORDER: SortOrder;
    const ALL: &'static [Self];

    fn as_str(&self) -> &'static str;
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortQuery {
    #[serde(default)]
    pub sort_by: Option<String>,
    #[serde(default)]
    pub sort_order: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sorting<K> {
    pub key: K,
    pub order: SortOrder,
}

impl SortOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            SortOrder::Asc => "asc",
            SortOrder::Desc => "desc",
        }
    }
}

impl SortQuery {
    pub fn validate<K: SortKey>(self) -> AppResult<Sorting<K>> {
        let key = match clean(self.sort_by) {
            None => K::DEFAULT,
            Some(raw) => *K::ALL
                .iter()
                .find(|key| key.as_str() == raw)
                .ok_or_else(|| AppError::validation(INVALID_SORT_KEY_MESSAGE))?,
        };
        let order = match clean(self.sort_order).as_deref() {
            None => K::DEFAULT_ORDER,
            Some("asc") => SortOrder::Asc,
            Some("desc") => SortOrder::Desc,
            Some(_) => return Err(AppError::validation(INVALID_SORT_ORDER_MESSAGE)),
        };
        Ok(Sorting { key, order })
    }
}

impl<K: SortKey> Sorting<K> {
    pub fn default_for() -> Self {
        Sorting { key: K::DEFAULT, order: K::DEFAULT_ORDER }
    }

    pub fn key_name(&self) -> &'static str {
        self.key.as_str()
    }

    pub fn order_name(&self) -> &'static str {
        self.order.as_str()
    }
}

fn clean(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestKey {
        Name,
        Date,
    }

    impl SortKey for TestKey {
        const DEFAULT: Self = TestKey::Date;
        const DEFAULT_ORDER: SortOrder = SortOrder::Desc;
        const ALL: &'static [Self] = &[TestKey::Name, TestKey::Date];

        fn as_str(&self) -> &'static str {
            match self {
                TestKey::Name => "name",
                TestKey::Date => "date",
            }
        }
    }

    fn query(by: Option<&str>, order: Option<&str>) -> SortQuery {
        SortQuery { sort_by: by.map(str::to_owned), sort_order: order.map(str::to_owned) }
    }

    #[test]
    fn defaults_are_applied() {
        let sorting = query(None, Some(" ")).validate::<TestKey>().ok();
        assert_eq!(sorting, Some(Sorting { key: TestKey::Date, order: SortOrder::Desc }));
    }

    #[test]
    fn known_key_and_order_are_parsed() {
        let sorting = query(Some("name"), Some("asc")).validate::<TestKey>().ok();
        assert_eq!(sorting, Some(Sorting { key: TestKey::Name, order: SortOrder::Asc }));
    }

    #[test]
    fn unknown_values_are_rejected() {
        assert!(query(Some("password"), None).validate::<TestKey>().is_err());
        assert!(query(Some("name"), Some("up")).validate::<TestKey>().is_err());
    }
}
