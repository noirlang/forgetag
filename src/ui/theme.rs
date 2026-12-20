//! Noir Components v0.2 design system tokens for GPUI ("ink" dark & "paper" light monochrome palettes).

use gpui::{rgb, Hsla};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub mode: ThemeMode,
    pub bg: Hsla,
    pub sunk: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub line: Hsla,
    pub pane_line: Hsla,
    pub muted: Hsla,
    pub dim: Hsla,
    pub rail_dim: Hsla,
    pub fg: Hsla,
    pub bright: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub on_accent: Hsla,
    pub selected: Hsla,
    pub focus: Hsla,
    pub green: Hsla,
    pub cyan: Hsla,
    pub yellow: Hsla,
    pub yellow_border: Hsla,
    pub yellow_bg: Hsla,
    pub red: Hsla,
    pub red_bg: Hsla,
    pub accent_tint: Hsla,
    pub hover: Hsla,
    pub kind_tile_bg: Hsla,
    pub search_border: Hsla,
    pub glass_bg: Hsla,
    pub glass_strong_bg: Hsla,
    pub glass_border: Hsla,
    pub scrim: Hsla,
}

fn with_alpha(mut c: Hsla, alpha: f32) -> Hsla {
    c.a = alpha;
    c
}

impl Theme {
    /// Noir Components v0.2 "ink" (dark) palette.
    pub fn dark() -> Self {
        let bg: Hsla = rgb(0x1e1e1e).into();
        let sunk: Hsla = rgb(0x171717).into();
        let surface: Hsla = rgb(0x232323).into();
        let raised: Hsla = rgb(0x2c2c2c).into();
        let line: Hsla = rgb(0x303030).into();
        let muted: Hsla = rgb(0x474747).into();
        let dim: Hsla = rgb(0x8f8f8f).into();
        let fg: Hsla = rgb(0xd4d4d4).into();
        let bright: Hsla = rgb(0xffffff).into();
        let accent: Hsla = rgb(0xf5f5f5).into();
        let on_accent: Hsla = rgb(0x1e1e1e).into();
        let green: Hsla = rgb(0x30d158).into();
        let cyan: Hsla = rgb(0x64d2ff).into();
        let yellow: Hsla = rgb(0xffd60a).into();
        let red: Hsla = rgb(0xff453a).into();

        Self {
            mode: ThemeMode::Dark,
            bg,
            sunk,
            surface,
            raised,
            line,
            pane_line: with_alpha(line, 0.85),
            muted,
            dim,
            rail_dim: rgb(0xa3a3a3).into(),
            fg,
            bright,
            accent,
            accent_hover: rgb(0xe0e0e0).into(),
            on_accent,
            selected: rgb(0x2d2d2d).into(),
            focus: with_alpha(bright, 0.75),
            green,
            cyan,
            yellow,
            yellow_border: with_alpha(yellow, 0.42),
            yellow_bg: with_alpha(yellow, 0.12),
            red,
            red_bg: with_alpha(red, 0.14),
            accent_tint: with_alpha(accent, 0.12),
            hover: with_alpha(bright, 0.055),
            kind_tile_bg: with_alpha(bright, 0.08),
            search_border: with_alpha(bright, 0.12),
            glass_bg: with_alpha(surface, 0.90),
            glass_strong_bg: with_alpha(rgb(0x181818).into(), 0.96),
            glass_border: with_alpha(bright, 0.12),
            scrim: with_alpha(rgb(0x000000).into(), 0.50),
        }
    }

    /// Noir Components v0.2 "paper" (light) palette.
    pub fn light() -> Self {
        let bg: Hsla = rgb(0xf4efe6).into();
        let sunk: Hsla = rgb(0xebe5d9).into();
        let surface: Hsla = rgb(0xf8f4ec).into();
        let raised: Hsla = rgb(0xe2dccf).into();
        let line: Hsla = rgb(0xddd6c8).into();
        let muted: Hsla = rgb(0xcbc4b6).into();
        let dim: Hsla = rgb(0x69645b).into();
        let fg: Hsla = rgb(0x2a2723).into();
        let bright: Hsla = rgb(0x0f0e0c).into();
        let accent: Hsla = rgb(0x141311).into();
        let on_accent: Hsla = rgb(0xf4efe6).into();
        let green: Hsla = rgb(0x248a3d).into();
        let cyan: Hsla = rgb(0x0071a4).into();
        let yellow: Hsla = rgb(0xa05a00).into();
        let red: Hsla = rgb(0xd70015).into();

        Self {
            mode: ThemeMode::Light,
            bg,
            sunk,
            surface,
            raised,
            line,
            pane_line: with_alpha(line, 0.85),
            muted,
            dim,
            rail_dim: rgb(0x5c574f).into(),
            fg,
            bright,
            accent,
            accent_hover: rgb(0x2b2926).into(),
            on_accent,
            selected: rgb(0xe4ddd0).into(),
            focus: with_alpha(bright, 0.70),
            green,
            cyan,
            yellow,
            yellow_border: with_alpha(yellow, 0.42),
            yellow_bg: with_alpha(yellow, 0.12),
            red,
            red_bg: with_alpha(red, 0.12),
            accent_tint: with_alpha(accent, 0.10),
            hover: with_alpha(bright, 0.055),
            kind_tile_bg: with_alpha(bright, 0.08),
            search_border: with_alpha(bright, 0.12),
            glass_bg: with_alpha(surface, 0.92),
            glass_strong_bg: with_alpha(surface, 0.97),
            glass_border: with_alpha(bright, 0.10),
            scrim: with_alpha(bright, 0.22),
        }
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}
