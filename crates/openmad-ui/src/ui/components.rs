//! Reusable GPUI UI components aligned with Hallmark dark-mode discipline:
//! uniform 32px / 26px control heights, single-signal hover/active states, clean surface ladder (no card-in-card).

use crate::app::{KeyPickerTab, OpenMadApp};
use crate::i18n::Lang;
use crate::theme::{
    accent_hover, accent_pressed, bg_active, bg_elevated, bg_hover, bg_segment, bg_surface,
    bg_well, border_card, border_field, border_strong, border_subtle, contrast_on, font_inter,
    red_danger, text_muted, text_primary, text_secondary, type_scale, with_alpha, R_LG, R_MD, R_SM,
};
use crate::ui::icons::{icon, Icon};
use crate::widgets::text_input::TextInput;
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, Hsla, SharedString, Stateful, Styled, Window,
    div, hsla, prelude::*, px,
};
use openmad_core::keycodes::{KEYBOARD_PICKER_CODES, LAYER_PICKER_CODES, SYSTEM_PICKER_CODES};

/// Clean flat card elevated by lightness + 1px hairline (never both border and drop shadow).
pub fn card(
    title: impl Into<String>,
    desc: Option<String>,
    actions: Option<AnyElement>,
    body: AnyElement,
) -> Div {
    let mut header_left = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .flex_1()
        .min_w(px(0.0))
        .child(
            div()
                .text_size(px(type_scale::HEADING))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_primary())
                .child(title.into()),
        );
    if let Some(d) = desc {
        header_left = header_left.child(
            div()
                .text_size(px(type_scale::CAPTION))
                .text_color(text_muted())
                .child(d),
        );
    }

    let mut header_row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(14.0))
        .w_full()
        .child(header_left);

    if let Some(act) = actions {
        header_row =
            header_row.child(div().flex().items_center().gap(px(8.0)).flex_shrink_0().child(act));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .p(px(20.0))
        .rounded(px(R_LG))
        .bg(bg_surface())
        .border_1()
        .border_color(border_card())
        .font_family(font_inter())
        .child(header_row)
        .child(body)
}

/// Tinted well inside a card (surface ladder rung without adding a second bordered box).
pub fn well_box() -> Div {
    div().rounded(px(R_MD)).bg(bg_well())
}

pub fn badge(label: impl Into<String>, color: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .px(px(9.0))
        .py(px(3.5))
        .rounded(px(999.0))
        .bg(with_alpha(color, 0.13))
        .text_size(px(type_scale::CAPTION - 0.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .whitespace_nowrap()
        .child(label.into())
}

/// Primary filled CTA (32px). Reserved for the main action on a screen or modal.
pub fn primary_button(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    ic: Option<Icon>,
    accent: Hsla,
) -> Stateful<Div> {
    let fg = contrast_on(accent);
    let mut btn = div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(13.0))
        .h(px(32.0))
        .rounded(px(R_SM))
        .bg(accent)
        .text_size(px(type_scale::CAPTION + 1.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(move |h| h.bg(accent_hover(accent)))
        .active(move |a| a.bg(accent_pressed(accent)));

    if let Some(i) = ic {
        btn = btn.child(icon(i, 13.5, fg));
    }
    btn.child(label.into())
}

/// Quiet tinted accent button (32px) for secondary card-level commitments without competing with the main CTA.
pub fn accent_soft_button(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    ic: Option<Icon>,
    accent: Hsla,
) -> Stateful<Div> {
    let mut btn = div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(12.0))
        .h(px(32.0))
        .rounded(px(R_SM))
        .bg(with_alpha(accent, 0.14))
        .border_1()
        .border_color(with_alpha(accent, 0.34))
        .text_size(px(type_scale::CAPTION + 0.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(accent)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(move |h| h.bg(with_alpha(accent, 0.22)))
        .active(move |a| a.bg(with_alpha(accent, 0.10)));

    if let Some(i) = ic {
        btn = btn.child(icon(i, 13.0, accent));
    }
    btn.child(label.into())
}

/// Standard secondary button (32px, matches TextInput & Dropdown heights).
pub fn secondary_button(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    ic: Option<Icon>,
) -> Stateful<Div> {
    let mut btn = div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(12.0))
        .h(px(32.0))
        .rounded(px(R_SM))
        .bg(bg_elevated())
        .border_1()
        .border_color(border_subtle())
        .text_size(px(type_scale::CAPTION + 0.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(text_primary())
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|h| h.bg(bg_hover()).border_color(border_strong()))
        .active(|a| a.bg(bg_active()));

    if let Some(i) = ic {
        btn = btn.child(icon(i, 13.0, text_secondary()));
    }
    btn.child(label.into())
}

/// Compact 26px chip button (6px step below standard 32px controls).
pub fn compact_chip_button(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    active: bool,
    accent: Hsla,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .px(px(9.0))
        .h(px(26.0))
        .rounded(px(R_SM))
        .bg(if active { accent } else { bg_elevated() })
        .border_1()
        .border_color(if active { accent } else { border_subtle() })
        .text_size(px(type_scale::CAPTION - 0.5))
        .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
        .text_color(if active { contrast_on(accent) } else { text_secondary() })
        .cursor_pointer()
        .whitespace_nowrap()
        .when(!active, |el| {
            el.hover(|h| {
                h.bg(bg_hover())
                    .border_color(border_strong())
                    .text_color(text_primary())
            })
            .active(|a| a.bg(bg_active()))
        })
        .child(label.into())
}

pub fn danger_button(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    ic: Option<Icon>,
) -> Stateful<Div> {
    let mut btn = div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(12.0))
        .h(px(32.0))
        .rounded(px(R_SM))
        .bg(with_alpha(red_danger(), 0.12))
        .border_1()
        .border_color(with_alpha(red_danger(), 0.34))
        .text_size(px(type_scale::CAPTION + 0.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(red_danger())
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|h| h.bg(with_alpha(red_danger(), 0.22)))
        .active(|a| a.bg(with_alpha(red_danger(), 0.08)));

    if let Some(i) = ic {
        btn = btn.child(icon(i, 13.0, red_danger()));
    }
    btn.child(label.into())
}

pub fn icon_button(
    id: impl Into<SharedString>,
    ic: Icon,
    size: f32,
    color: Hsla,
    subtle: bool,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(R_SM))
        .bg(if subtle { hsla(0.0, 0.0, 0.0, 0.0) } else { bg_elevated() })
        .border_1()
        .border_color(if subtle { hsla(0.0, 0.0, 0.0, 0.0) } else { border_subtle() })
        .cursor_pointer()
        .hover(|h| h.bg(bg_hover()).border_color(border_strong()))
        .active(|a| a.bg(bg_active()))
        .child(icon(ic, size, color))
}

pub fn toggle_switch(
    id: impl Into<SharedString>,
    value: bool,
    accent: Hsla,
    on_toggle: impl Fn(bool, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let knob = div()
        .w(px(16.0))
        .h(px(16.0))
        .rounded(px(999.0))
        .bg(if value {
            contrast_on(accent)
        } else {
            text_primary()
        });

    div()
        .id(id.into())
        .flex()
        .items_center()
        .when(value, |el| el.justify_end())
        .when(!value, |el| el.justify_start())
        .w(px(40.0))
        .h(px(22.0))
        .px(px(2.5))
        .rounded(px(999.0))
        .bg(if value { accent } else { bg_elevated() })
        .border_1()
        .border_color(if value { accent } else { border_field() })
        .cursor_pointer()
        .hover(move |h| {
            h.bg(if value {
                accent_hover(accent)
            } else {
                bg_hover()
            })
        })
        .on_click(move |_, window, cx| on_toggle(!value, window, cx))
        .child(knob)
}

pub fn toggle_row(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    desc: Option<String>,
    value: bool,
    accent: Hsla,
    on_toggle: impl Fn(bool, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let mut left = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .flex_1()
        .min_w(px(0.0))
        .child(
            div()
                .text_size(px(type_scale::BODY))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_primary())
                .child(label.into()),
        );
    if let Some(d) = desc {
        left = left.child(
            div()
                .text_size(px(type_scale::CAPTION))
                .text_color(text_muted())
                .child(d),
        );
    }

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .w_full()
        .child(left)
        .child(toggle_switch(id, value, accent, on_toggle))
}

pub fn segmented<T: Copy + PartialEq + 'static>(
    id_prefix: &'static str,
    items: &[(T, &'static str)],
    active: T,
    accent: Hsla,
    on_select: impl Fn(T, &mut Window, &mut gpui::App) + 'static + Clone,
) -> Div {
    let mut bar = div()
        .flex()
        .items_center()
        .gap(px(3.0))
        .p(px(3.0))
        .rounded(px(R_MD))
        .bg(bg_segment())
        .border_1()
        .border_color(border_subtle());

    for (idx, &(val, lbl)) in items.iter().enumerate() {
        let is_active = active == val;
        let cb = on_select.clone();
        bar = bar.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .px(px(12.0))
                .h(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(R_SM))
                .bg(if is_active {
                    bg_elevated()
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
                .border_1()
                .border_color(if is_active {
                    with_alpha(accent, 0.45)
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
                .text_size(px(type_scale::CAPTION + 0.5))
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    text_primary()
                } else {
                    text_secondary()
                })
                .cursor_pointer()
                .whitespace_nowrap()
                .when(!is_active, |el| {
                    el.hover(|h| h.bg(bg_well()).text_color(text_primary()))
                })
                .on_click(move |_, window, cx| cb(val, window, cx))
                .child(lbl),
        );
    }

    bar
}

/// Standard 32px dropdown trigger matching TextInput and button heights.
pub fn dropdown_trigger(
    id: impl Into<SharedString>,
    label: impl Into<String>,
    min_w: f32,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .min_w(px(min_w))
        .h(px(32.0))
        .px(px(11.0))
        .rounded(px(R_SM))
        .bg(bg_elevated())
        .border_1()
        .border_color(border_field())
        .text_size(px(type_scale::CAPTION + 1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(text_primary())
        .cursor_pointer()
        .hover(|h| h.bg(bg_hover()).border_color(border_strong()))
        .active(|a| a.bg(bg_active()))
        .child(div().whitespace_nowrap().child(label.into()))
        .child(icon(Icon::ChevronDown, 13.0, text_secondary()))
}

/// Standalone empty state card (used at page level when no device is connected).
pub fn empty_state(
    ic: Icon,
    title: impl Into<String>,
    body: impl Into<String>,
    extra: Option<AnyElement>,
    accent: Hsla,
) -> Div {
    let inner = empty_state_inline(ic, title, body, extra, accent);
    div()
        .w_full()
        .rounded(px(R_LG))
        .bg(bg_surface())
        .border_1()
        .border_color(border_card())
        .child(inner)
}

/// Inline empty state well for use inside an existing card (never nests a card inside a card).
pub fn empty_state_inline(
    ic: Icon,
    title: impl Into<String>,
    body: impl Into<String>,
    extra: Option<AnyElement>,
    accent: Hsla,
) -> Div {
    let icon_wrap = div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(48.0))
        .h(px(48.0))
        .rounded(px(999.0))
        .bg(with_alpha(accent, 0.12))
        .child(icon(ic, 22.0, accent));

    let mut col = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .w_full()
        .py(px(28.0))
        .px(px(20.0))
        .rounded(px(R_MD))
        .bg(bg_well())
        .child(icon_wrap)
        .child(
            div()
                .text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_primary())
                .child(title.into()),
        )
        .child(
            div()
                .text_size(px(type_scale::BODY))
                .text_color(text_secondary())
                .child(body.into()),
        );

    if let Some(ex) = extra {
        col = col.child(ex);
    }
    col
}

pub fn keycode_picker(
    lang: Lang,
    pick_tab: KeyPickerTab,
    search_input: &Entity<TextInput>,
    search_text: &str,
    accent: Hsla,
    cx: &mut Context<OpenMadApp>,
) -> Div {
    let pick_items = [
        (KeyPickerTab::Keyboard, lang.t("Teclas Padrão", "Keyboard")),
        (KeyPickerTab::System, lang.t("Sistema / Mídia", "System / Media")),
        (KeyPickerTab::Macro, "Macros"),
        (KeyPickerTab::Layer, lang.t("Camadas (Fn)", "Layers (Fn)")),
    ];

    let app_entity = cx.entity().clone();
    let pick_seg = segmented("kc-tab", &pick_items, pick_tab, accent, move |tab, _, cx| {
        app_entity.update(cx, |this, cx| {
            this.pick_tab = tab;
            cx.notify();
        });
    });

    let search_box = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .w(px(270.0))
        .child(icon(Icon::Search, 14.0, text_muted()))
        .child(div().flex_1().child(search_input.clone()));

    let q = search_text.trim().to_lowercase();
    let all_codes: Vec<(u16, String)> = match pick_tab {
        KeyPickerTab::Keyboard => KEYBOARD_PICKER_CODES
            .iter()
            .map(|&(k, lbl)| (k, lbl.to_string()))
            .collect(),
        KeyPickerTab::System => SYSTEM_PICKER_CODES
            .iter()
            .map(|&(k, lbl)| (k, lbl.to_string()))
            .collect(),
        KeyPickerTab::Macro => (0..16u16).map(|i| (0x7700 + i, format!("M{i}"))).collect(),
        KeyPickerTab::Layer => LAYER_PICKER_CODES
            .iter()
            .map(|&(k, lbl)| (k, lbl.to_string()))
            .collect(),
    };

    let codes: Vec<(u16, String)> = if q.is_empty() {
        all_codes
    } else {
        all_codes
            .into_iter()
            .filter(|(_, lbl)| lbl.to_lowercase().contains(&q))
            .collect()
    };

    let mut grid = div().flex().flex_col().gap(px(6.0)).w_full();
    if codes.is_empty() {
        grid = grid.child(
            div()
                .py(px(12.0))
                .text_size(px(type_scale::BODY))
                .text_color(text_muted())
                .child(lang.t(
                    "Nenhuma tecla encontrada para esta busca.",
                    "No keycodes match your search.",
                )),
        );
    } else {
        const COLS: usize = 10;
        for (row_idx, chunk) in codes.chunks(COLS).enumerate() {
            let mut r = div().flex().items_center().gap(px(6.0)).w_full();
            for (col_idx, (kc, label)) in chunk.iter().enumerate() {
                let kc_val = *kc;
                let app_ent = cx.entity().clone();
                r = r.child(
                    div()
                        .id(SharedString::from(format!("kc-{row_idx}-{col_idx}-{kc_val}")))
                        .flex_1()
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(4.0))
                        .rounded(px(R_SM))
                        .bg(bg_well())
                        .border_1()
                        .border_color(border_subtle())
                        .text_size(px(type_scale::CAPTION - 0.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(text_primary())
                        .cursor_pointer()
                        .hover(move |h| {
                            h.bg(with_alpha(accent, 0.18))
                                .border_color(with_alpha(accent, 0.65))
                        })
                        .active(|a| a.bg(bg_active()))
                        .on_click(move |_, _, cx| {
                            app_ent.update(cx, |this, cx| {
                                this.on_keycode_picked(kc_val, cx);
                            });
                        })
                        .child(label.clone()),
                );
            }
            for _ in chunk.len()..COLS {
                r = r.child(div().flex_1());
            }
            grid = grid.child(r);
        }
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .w_full()
                .child(pick_seg)
                .child(search_box),
        )
        .child(grid)
}
