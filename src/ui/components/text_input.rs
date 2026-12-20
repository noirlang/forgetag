//! Reusable single-line and multi-line GPUI text input entity with clipboard, cursor,
//! Turkish UTF-8 char-boundary safety, and Escape/ArrowDown/Enter events.

use gpui::{
    div, prelude::*, px, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, Hsla,
    IntoElement, KeyDownEvent, MouseButton, Render, SharedString, Window,
};

#[derive(Clone, Debug)]
pub enum TextInputEvent {
    Changed(String),
    Submitted(String),
    Escape,
    ArrowDown,
    ArrowUp,
}

pub struct TextInput {
    pub value: String,
    pub placeholder: SharedString,
    pub multiline: bool,
    pub cursor: usize,
    pub focus_handle: FocusHandle,
    pub text_color: Hsla,
    pub placeholder_color: Hsla,
    pub caret_color: Hsla,
    pub font_size: f32,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(
        placeholder: impl Into<SharedString>,
        multiline: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            value: String::new(),
            placeholder: placeholder.into(),
            multiline,
            cursor: 0,
            focus_handle: cx.focus_handle(),
            text_color: gpui::rgb(0xffffff).into(),
            placeholder_color: gpui::rgb(0x8f8f8f).into(),
            caret_color: gpui::rgb(0xf5f5f5).into(),
            font_size: 14.0,
        }
    }

    pub fn set_colors(&mut self, text_color: Hsla, placeholder_color: Hsla, caret_color: Hsla) {
        self.text_color = text_color;
        self.placeholder_color = placeholder_color;
        self.caret_color = caret_color;
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<SharedString>) {
        self.placeholder = placeholder.into();
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        self.cursor = self.value.len();
        cx.notify();
    }

    pub fn text(&self) -> &str {
        &self.value
    }

    fn clamp_cursor(&mut self) {
        if self.cursor > self.value.len() {
            self.cursor = self.value.len();
        }
        while self.cursor > 0 && !self.value.is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
    }

    fn move_left(&mut self) {
        self.clamp_cursor();
        if self.cursor == 0 {
            return;
        }
        let mut idx = self.cursor - 1;
        while idx > 0 && !self.value.is_char_boundary(idx) {
            idx -= 1;
        }
        self.cursor = idx;
    }

    fn move_right(&mut self) {
        self.clamp_cursor();
        if self.cursor >= self.value.len() {
            return;
        }
        let mut idx = self.cursor + 1;
        while idx < self.value.len() && !self.value.is_char_boundary(idx) {
            idx += 1;
        }
        self.cursor = idx;
    }

    fn insert_str(&mut self, s: &str, cx: &mut Context<Self>) {
        self.clamp_cursor();
        let filtered: String = if self.multiline {
            s.replace("\r\n", "\n")
        } else {
            s.replace(['\r', '\n'], " ")
        };
        if filtered.is_empty() {
            return;
        }
        self.value.insert_str(self.cursor, &filtered);
        self.cursor += filtered.len();
        cx.emit(TextInputEvent::Changed(self.value.clone()));
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let mod_key = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;

        if mod_key {
            match key {
                "v" | "V" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(text) = item.text() {
                            self.insert_str(&text, cx);
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "c" | "C" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" | "X" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.value.clear();
                        self.cursor = 0;
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "u" | "U" => {
                    self.value.clear();
                    self.cursor = 0;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "a" | "A" => {
                    self.cursor = self.value.len();
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "backspace" => {
                    self.clamp_cursor();
                    if self.cursor > 0 {
                        let end = self.cursor;
                        let prefix = &self.value[..end];
                        let trimmed = prefix.trim_end();
                        let start = trimmed
                            .rfind(char::is_whitespace)
                            .map(|i| i + 1)
                            .unwrap_or(0);
                        self.value.drain(start..end);
                        self.cursor = start;
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        }

        match key {
            "escape" => {
                cx.emit(TextInputEvent::Escape);
                cx.stop_propagation();
            }
            "down" if !self.multiline => {
                cx.emit(TextInputEvent::ArrowDown);
                cx.stop_propagation();
            }
            "up" if !self.multiline => {
                cx.emit(TextInputEvent::ArrowUp);
                cx.stop_propagation();
            }
            "backspace" => {
                self.clamp_cursor();
                if self.cursor > 0 {
                    let prev = self.cursor;
                    self.move_left();
                    self.value.drain(self.cursor..prev);
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "delete" => {
                self.clamp_cursor();
                if self.cursor < self.value.len() {
                    let start = self.cursor;
                    let mut end = start + 1;
                    while end < self.value.len() && !self.value.is_char_boundary(end) {
                        end += 1;
                    }
                    self.value.drain(start..end);
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" => {
                self.move_left();
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                self.move_right();
                cx.notify();
                cx.stop_propagation();
            }
            "home" => {
                self.cursor = 0;
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                self.cursor = self.value.len();
                cx.notify();
                cx.stop_propagation();
            }
            "enter" => {
                if self.multiline && !event.keystroke.modifiers.shift {
                    self.insert_str("\n", cx);
                } else {
                    cx.emit(TextInputEvent::Submitted(self.value.clone()));
                }
                cx.stop_propagation();
            }
            "space" => {
                self.insert_str(" ", cx);
                cx.stop_propagation();
            }
            _ => {
                if let Some(ch) = &event.keystroke.key_char {
                    if !ch.is_empty() && !ch.chars().all(|c| c.is_control()) {
                        self.insert_str(ch, cx);
                        cx.stop_propagation();
                    }
                } else if key.chars().count() == 1 && !event.keystroke.modifiers.alt {
                    let text = if event.keystroke.modifiers.shift {
                        key.to_uppercase()
                    } else {
                        key.to_string()
                    };
                    self.insert_str(&text, cx);
                    cx.stop_propagation();
                }
            }
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        self.clamp_cursor();
        let is_empty = self.value.is_empty();
        let text_color = self.text_color;
        let placeholder_color = self.placeholder_color;
        let caret_color = self.caret_color;
        let font_size = self.font_size;

        let content = if is_empty {
            div()
                .flex()
                .items_center()
                .w_full()
                .text_size(px(font_size))
                .text_color(placeholder_color)
                .child(if focused {
                    div()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w(px(1.5))
                                .h(px(font_size * 1.15))
                                .bg(caret_color)
                                .mr(px(1.0)),
                        )
                        .child(self.placeholder.clone())
                } else {
                    div().child(self.placeholder.clone())
                })
        } else if !self.multiline {
            let before = self.value[..self.cursor].to_string();
            let after = self.value[self.cursor..].to_string();
            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(font_size))
                .text_color(text_color)
                .child(before)
                .when(focused, |d| {
                    d.child(div().w(px(1.5)).h(px(font_size * 1.15)).bg(caret_color))
                })
                .child(after)
        } else {
            let before = self.value[..self.cursor].to_string();
            let after = self.value[self.cursor..].to_string();
            let combined = if focused {
                format!("{before}│{after}")
            } else {
                self.value.clone()
            };
            div()
                .w_full()
                .text_size(px(font_size))
                .line_height(px(font_size * 1.45))
                .text_color(text_color)
                .child(combined)
        };

        div()
            .id(("text-input", cx.entity_id()))
            .track_focus(&self.focus_handle)
            .w_full()
            .h_full()
            .flex()
            .when(!self.multiline, |d| d.items_center())
            .when(self.multiline, |d| d.items_start())
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus_handle, cx);
                    this.cursor = this.value.len();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(Self::on_key_down))
            .child(content)
    }
}
