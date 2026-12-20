//! Solid Signal Green match highlighting (The Solid Proof Rule from DESIGN.md).

use crate::core::highlight::match_byte_ranges;
use crate::ui::theme::Theme;
use gpui::{HighlightStyle, IntoElement, StyledText};

/// Renders `text` with Turkish-aware match ranges highlighted as solid Signal Green
/// blocks with `on_accent` ink.
pub fn highlighted_text(text: &str, query: &str, theme: Theme) -> impl IntoElement {
    let ranges = match_byte_ranges(text, query);
    if ranges.is_empty() {
        return StyledText::new(text.to_string());
    }

    let style = HighlightStyle {
        background_color: Some(theme.accent),
        color: Some(theme.on_accent),
        ..Default::default()
    };
    let highlights = ranges.into_iter().map(|r| (r, style)).collect::<Vec<_>>();
    StyledText::new(text.to_string()).with_highlights(highlights)
}
