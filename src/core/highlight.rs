//! Turkish-aware search term highlighting that maps folded matches back to original byte ranges.

use std::ops::Range;

/// Returns byte ranges in `text` that match any token from `query` using
/// one-to-one Turkish-aware folding (`forgetag_search::fold`).
pub fn match_byte_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let terms = forgetag_search::tokens(query);
    if terms.is_empty() || text.is_empty() {
        return Vec::new();
    }

    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let folded: Vec<char> = forgetag_search::fold(text).chars().collect();
    if chars.len() != folded.len() {
        return Vec::new();
    }

    let mut char_ranges: Vec<(usize, usize)> = Vec::new();

    for term in &terms {
        let needle: Vec<char> = term.chars().collect();
        if needle.is_empty() || needle.len() > folded.len() {
            continue;
        }
        for start in 0..=folded.len() - needle.len() {
            if folded[start..start + needle.len()] == needle[..] {
                char_ranges.push((start, start + needle.len()));
            }
        }
    }

    if char_ranges.is_empty() {
        return Vec::new();
    }

    char_ranges.sort_by_key(|r| r.0);
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(char_ranges.len());
    for (start, end) in char_ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    merged
        .into_iter()
        .map(|(start_char, end_char)| {
            let start_byte = chars[start_char].0;
            let end_byte = if end_char < chars.len() {
                chars[end_char].0
            } else {
                text.len()
            };
            start_byte..end_byte
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_turkish_original_spelling() {
        let text = "IŞIK DAĞITIM A.Ş. Kasım 2026 elektrik faturası";
        let ranges = match_byte_ranges(text, "isik");
        assert_eq!(ranges.len(), 1);
        assert_eq!(&text[ranges[0].clone()], "IŞIK");
    }

    #[test]
    fn merges_overlapping_terms() {
        let text = "Kira sözleşmesi";
        let ranges = match_byte_ranges(text, "soz sozles");
        assert_eq!(ranges.len(), 1);
        assert_eq!(&text[ranges[0].clone()], "sözleş");
    }
}
