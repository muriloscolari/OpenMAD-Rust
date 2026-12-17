//! Lightweight, crisp single-line GPUI TextInput with focus ring, caret, and clipboard support.

use crate::theme::{
    bg_input, border_field, border_strong, font_inter, text_muted, text_primary, type_scale,
    with_alpha, R_SM,
};
use gpui::{
    ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, Hsla, KeyDownEvent, MouseButton,
    MouseDownEvent, Render, SharedString, Window, div, prelude::*, px,
};

#[derive(Debug, Clone)]
pub enum TextInputEvent {
    Changed(String),
    Submitted,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    value: String,
    cursor: usize, // char index
    placeholder: SharedString,
    accent: Hsla,
    selected_all: bool,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(
        cx: &mut Context<Self>,
        placeholder: impl Into<SharedString>,
        initial: impl Into<String>,
        accent: Hsla,
    ) -> Self {
        let value = initial.into();
        let cursor = value.chars().count();
        Self {
            focus_handle: cx.focus_handle(),
            value,
            cursor,
            placeholder: placeholder.into(),
            accent,
            selected_all: false,
        }
    }

    pub fn set_value(&mut self, next: impl Into<String>, cx: &mut Context<Self>) {
        let next = next.into();
        if self.value != next {
            self.value = next;
            self.cursor = self.value.chars().count();
            self.selected_all = false;
            cx.notify();
        }
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<SharedString>, cx: &mut Context<Self>) {
        let p = placeholder.into();
        if self.placeholder != p {
            self.placeholder = p;
            cx.notify();
        }
    }

    pub fn set_accent(&mut self, accent: Hsla, cx: &mut Context<Self>) {
        if self.accent != accent {
            self.accent = accent;
            cx.notify();
        }
    }

    fn byte_index_for_char(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.value.len())
    }

    fn insert_text(&mut self, s: &str, cx: &mut Context<Self>) {
        let clean: String = s.chars().filter(|c| !c.is_control()).collect();
        if clean.is_empty() {
            return;
        }
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
        }
        let byte_idx = self.byte_index_for_char(self.cursor);
        self.value.insert_str(byte_idx, &clean);
        self.cursor += clean.chars().count();
        let v = self.value.clone();
        cx.emit(TextInputEvent::Changed(v));
        cx.notify();
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let ctrl_or_cmd = ks.modifiers.control || ks.modifiers.platform;

        if ctrl_or_cmd {
            match ks.key.as_str() {
                "a" => {
                    self.selected_all = !self.value.is_empty();
                    self.cursor = self.value.chars().count();
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "c" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.value.clear();
                        self.cursor = 0;
                        self.selected_all = false;
                        cx.emit(TextInputEvent::Changed(String::new()));
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(text) = item.text() {
                            self.insert_text(&text, cx);
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        match ks.key.as_str() {
            "backspace" => {
                if self.selected_all {
                    self.value.clear();
                    self.cursor = 0;
                    self.selected_all = false;
                    cx.emit(TextInputEvent::Changed(String::new()));
                    cx.notify();
                } else if self.cursor > 0 {
                    let start = self.byte_index_for_char(self.cursor - 1);
                    let end = self.byte_index_for_char(self.cursor);
                    self.value.replace_range(start..end, "");
                    self.cursor -= 1;
                    let v = self.value.clone();
                    cx.emit(TextInputEvent::Changed(v));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "delete" => {
                let len = self.value.chars().count();
                if self.selected_all {
                    self.value.clear();
                    self.cursor = 0;
                    self.selected_all = false;
                    cx.emit(TextInputEvent::Changed(String::new()));
                    cx.notify();
                } else if self.cursor < len {
                    let start = self.byte_index_for_char(self.cursor);
                    let end = self.byte_index_for_char(self.cursor + 1);
                    self.value.replace_range(start..end, "");
                    let v = self.value.clone();
                    cx.emit(TextInputEvent::Changed(v));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" => {
                self.selected_all = false;
                if self.cursor > 0 {
                    self.cursor -= 1;
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "right" => {
                self.selected_all = false;
                let len = self.value.chars().count();
                if self.cursor < len {
                    self.cursor += 1;
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "home" => {
                self.selected_all = false;
                self.cursor = 0;
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                self.selected_all = false;
                self.cursor = self.value.chars().count();
                cx.notify();
                cx.stop_propagation();
            }
            "enter" => {
                cx.emit(TextInputEvent::Submitted);
                cx.stop_propagation();
            }
            "escape" => {
                self.selected_all = false;
                window.blur(cx);
                cx.notify();
                cx.stop_propagation();
            }
            "space" => {
                if !ctrl_or_cmd && !ks.modifiers.alt {
                    self.insert_text(" ", cx);
                    cx.stop_propagation();
                }
            }
            _ => {
                let allow_char = (!ctrl_or_cmd && !ks.modifiers.alt) || ev.prefer_character_input;
                if allow_char {
                    if let Some(ref ch) = ks.key_char {
                        self.insert_text(ch, cx);
                        cx.stop_propagation();
                    } else if !ctrl_or_cmd && !ks.modifiers.alt && ks.key.chars().count() == 1 {
                        let s = if ks.modifiers.shift {
                            ks.key.to_uppercase()
                        } else {
                            ks.key.clone()
                        };
                        self.insert_text(&s, cx);
                        cx.stop_propagation();
                    }
                }
            }
        }
    }

    fn on_mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if ev.button == MouseButton::Left {
            window.focus(&self.focus_handle, cx);
            if ev.click_count >= 2 {
                self.selected_all = !self.value.is_empty();
            } else {
                self.selected_all = false;
                self.cursor = self.value.chars().count();
            }
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        let accent = self.accent;
        let border = if focused { accent } else { border_field() };

        let content = if self.value.is_empty() {
            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .child(if focused {
                    div().w(px(1.5)).h(px(14.0)).bg(accent).mr(px(1.0))
                } else {
                    div()
                })
                .child(
                    div()
                        .text_color(text_muted())
                        .text_size(px(type_scale::CAPTION + 0.5))
                        .whitespace_nowrap()
                        .child(self.placeholder.clone()),
                )
        } else if self.selected_all && focused {
            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .child(
                    div()
                        .px(px(2.0))
                        .rounded(px(3.0))
                        .bg(with_alpha(accent, 0.32))
                        .text_color(text_primary())
                        .text_size(px(type_scale::CAPTION + 0.5))
                        .whitespace_nowrap()
                        .child(self.value.clone()),
                )
        } else {
            let split = self.byte_index_for_char(self.cursor);
            let before = self.value[..split].to_string();
            let after = self.value[split..].to_string();
            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .text_color(text_primary())
                .text_size(px(type_scale::CAPTION + 0.5))
                .whitespace_nowrap()
                .child(before)
                .when(focused, |el| {
                    el.child(div().w(px(1.5)).h(px(14.0)).bg(accent).flex_shrink_0())
                })
                .child(after)
        };

        div()
            .occlude()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .flex()
            .items_center()
            .w_full()
            .h(px(32.0))
            .px(px(10.0))
            .rounded(px(R_SM))
            .bg(bg_input())
            .border_1()
            .border_color(border)
            .when(!focused, |el| el.hover(|h| h.border_color(border_strong())))
            .font_family(font_inter())
            .cursor_text()
            .child(content)
    }
}
