//! Search query model and backend abstraction for forgetag.

use forgetag_core::{ItemId, LibraryId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub library_ids: Vec<LibraryId>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub item_id: ItemId,
    pub library_id: LibraryId,
    pub title: String,
    pub score: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum QueryError {
    #[error("failed to parse query: {0}")]
    Parse(String),
}

pub trait SearchBackend: Send + Sync {
    fn search(&self, request: SearchRequest) -> Result<Vec<SearchHit>, QueryError>;
}

/// Maps one character to its search form. The mapping is always one-to-one so
/// offsets in folded text can be applied to the original text.
fn fold_char(character: char) -> char {
    match character {
        'ı' | 'İ' | 'I' => 'i',
        'ş' | 'Ş' => 's',
        'ğ' | 'Ğ' => 'g',
        'ç' | 'Ç' => 'c',
        'ö' | 'Ö' => 'o',
        'ü' | 'Ü' => 'u',
        other => other.to_lowercase().next().unwrap_or(other),
    }
}

/// Case-insensitive, Turkish-aware search form of `value`.
pub fn fold(value: &str) -> String {
    value.chars().map(fold_char).collect()
}

pub fn tokens(query: &str) -> Vec<String> {
    fold(query)
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .collect()
}

/// Builds an FTS5 prefix query. Tokens are alphanumeric, so user input cannot
/// inject FTS syntax.
pub fn fts_query(tokens: &[String]) -> Option<String> {
    if tokens.is_empty() {
        return None;
    }

    Some(
        tokens
            .iter()
            .map(|token| format!("\"{token}\"*"))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

pub fn matches_all(folded_haystack: &str, tokens: &[String]) -> bool {
    tokens
        .iter()
        .all(|token| folded_haystack.contains(token.as_str()))
}

/// Returns original text around the earliest token match.
pub fn snippet(text: &str, tokens: &[String], radius: usize) -> Option<String> {
    let folded = fold(text);
    let byte_offset = tokens
        .iter()
        .filter_map(|token| folded.find(token.as_str()))
        .min()?;
    let position = folded[..byte_offset].chars().count();
    let start = position.saturating_sub(radius);
    let excerpt = text
        .chars()
        .skip(start)
        .take(radius * 2)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let prefix = if start > 0 { "…" } else { "" };
    let suffix = if text.chars().count() > start + radius * 2 {
        "…"
    } else {
        ""
    };

    Some(format!("{prefix}{excerpt}{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_turkish_letters_both_ways() {
        assert_eq!(fold("IŞIK Çiğdem İZMİR"), "isik cigdem izmir");
        assert_eq!(tokens("sınıf-listesi"), vec!["sinif", "listesi"]);
    }

    #[test]
    fn query_cannot_inject_fts_syntax() {
        let parsed = tokens("foo\" OR title:* NEAR(");
        assert_eq!(
            fts_query(&parsed).unwrap(),
            "\"foo\"* \"or\"* \"title\"* \"near\"*"
        );
        assert_eq!(fts_query(&tokens("\"*()")), None);
    }

    #[test]
    fn snippet_keeps_original_spelling() {
        let found = snippet("Bu belge SINIF listesini içerir", &tokens("sinif"), 8).unwrap();
        assert!(found.contains("SINIF"), "{found}");
    }
}
