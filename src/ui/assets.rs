//! Embedded Lucide SVG icons, forgetag logo, and Geist / Cal Sans / Geist Mono fonts.

use gpui::{img, prelude::*, px, svg, AnyElement, App, AssetSource, Hsla, Result, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;

pub const FONT_SANS: &str = "Geist";
pub const FONT_DISPLAY: &str = "Cal Sans";
pub const FONT_MONO: &str = "Geist Mono";

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        Ok(Self::get(path).map(|f| f.data))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

pub fn load_embedded_fonts(cx: &App) {
    let mut font_bytes: Vec<Cow<'static, [u8]>> = Vec::new();
    for path in [
        "fonts/Geist-Regular.ttf",
        "fonts/GeistMono-Regular.ttf",
        "fonts/CalSans-Regular.ttf",
    ] {
        if let Some(file) = Assets::get(path) {
            font_bytes.push(file.data);
        }
    }
    if !font_bytes.is_empty() {
        let _ = cx.text_system().add_fonts(font_bytes);
    }
}

pub fn icon(name: &str, size_px: f32, color: Hsla) -> AnyElement {
    let path: SharedString = format!("icons/{name}.svg").into();
    svg()
        .path(path)
        .size(px(size_px))
        .text_color(color)
        .flex_shrink_0()
        .into_any_element()
}

pub fn logo_image(size_px: f32, radius_px: f32) -> AnyElement {
    img("logo.png")
        .size(px(size_px))
        .rounded(px(radius_px))
        .flex_shrink_0()
        .into_any_element()
}
