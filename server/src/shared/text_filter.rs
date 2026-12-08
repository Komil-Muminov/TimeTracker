use crate::error::{AppError, AppResult};

const MAX_FILTER_LEN: usize = 100;
const FILTER_TOO_LONG_MESSAGE: &str = "Значение фильтра не может быть длиннее 100 символов";
const LIKE_SPECIAL_CHARS: [char; 3] = ['\\', '%', '_'];

pub fn like_pattern(raw: Option<String>) -> AppResult<Option<String>> {
    let Some(query) = raw.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if query.chars().count() > MAX_FILTER_LEN {
        return Err(AppError::validation(FILTER_TOO_LONG_MESSAGE));
    }
    let escaped: String = query
        .chars()
        .flat_map(|symbol| match LIKE_SPECIAL_CHARS.contains(&symbol) {
            true => vec!['\\', symbol],
            false => vec![symbol],
        })
        .collect();
    Ok(Some(format!("%{escaped}%")))
}

pub fn parse_flag(raw: Option<String>, message: &str) -> AppResult<bool> {
    match raw.as_deref().map(str::trim) {
        None | Some("") | Some("false") => Ok(false),
        Some("true") => Ok(true),
        Some(_) => Err(AppError::validation(message)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_means_no_filter() {
        assert_eq!(like_pattern(None).ok(), Some(None));
        assert_eq!(like_pattern(Some("   ".to_owned())).ok(), Some(None));
    }

    #[test]
    fn query_is_trimmed_and_wrapped() {
        assert_eq!(like_pattern(Some("  Иван ".to_owned())).ok(), Some(Some("%Иван%".to_owned())));
    }

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(like_pattern(Some("100%_a\\b".to_owned())).ok(), Some(Some("%100\\%\\_a\\\\b%".to_owned())));
    }

    #[test]
    fn too_long_query_is_rejected() {
        assert!(like_pattern(Some("я".repeat(101))).is_err());
    }

    #[test]
    fn flag_accepts_only_boolean_words() {
        assert_eq!(parse_flag(Some("true".to_owned()), "x").ok(), Some(true));
        assert_eq!(parse_flag(None, "x").ok(), Some(false));
        assert!(parse_flag(Some("yes".to_owned()), "x").is_err());
    }
}
