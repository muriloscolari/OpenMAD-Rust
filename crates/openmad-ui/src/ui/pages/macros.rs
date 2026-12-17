//! Onboard macros page: 16 shared slots, live keyboard recorder, visual keycode picker, and byte buffer meter.

use crate::app::{ActivePopover, OpenMadApp};
use crate::theme::{amber_warn, green_ok, red_danger, text_muted, text_primary, type_scale};
use crate::ui::components::{
    accent_soft_button, badge, card, compact_chip_button, danger_button, dropdown_trigger,
    empty_state_inline, icon_button, keycode_picker, secondary_button, well_box,
};
use crate::ui::icons::Icon;
use gpui::{Context, Div, FontWeight, Hsla, Window, div, prelude::*, px};
use openmad_core::features::{encoded_macro_len, MacroStep};
use openmad_core::keycodes;
use openmad_core::sampler::DeviceCommand;

impl OpenMadApp {
    pub fn view_macros_page(
        &self,
        accent: Hsla,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let l = self.lang;

        let mut total_used = 0usize;
        let mut buf_cap = 0usize;
        if let Some(ref cfg) = self.snap.config {
            buf_cap = cfg.macro_buffer_size;
            for (idx, m) in cfg.macros.iter().enumerate() {
                let steps = if idx == self.macro_slot {
                    &self.macro_steps
                } else {
                    m
                };
                total_used += encoded_macro_len(steps) + 1;
            }
        } else {
            total_used = encoded_macro_len(&self.macro_steps) + 1;
        }

        let mut slots = div().flex().items_center().gap(px(5.0)).flex_wrap();
        for i in 0..16usize {
            let has_steps = if i == self.macro_slot {
                !self.macro_steps.is_empty()
            } else {
                self.snap
                    .config
                    .as_ref()
                    .and_then(|c| c.macros.get(i))
                    .is_some_and(|m| !m.is_empty())
            };
            let lbl = if has_steps { format!("M{i}•") } else { format!("M{i}") };
            slots = slots.child(
                compact_chip_button(format!("macro-slot-{i}"), lbl, self.macro_slot == i, accent)
                    .on_click(cx.listener(move |this, _, _, cx| this.select_macro_slot(i, cx))),
            );
        }

        let mut add_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .child(
                dropdown_trigger("macro-kind-btn", self.macro_step_kind.clone(), 92.0).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.active_popover = Some(ActivePopover::MacroKind);
                        cx.notify();
                    }),
                ),
            )
            .child(div().flex_1().child(self.input_macro_val.clone()));

        if matches!(self.macro_step_kind.as_str(), "tap" | "down" | "up") {
            add_row = add_row.child(
                secondary_button(
                    "macro-pick-key",
                    l.t("Escolher Tecla", "Pick Key"),
                    Some(Icon::Keyboard),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.macro_picker_open = !this.macro_picker_open;
                    cx.notify();
                })),
            );
        }

        add_row = add_row.child(
            secondary_button(
                "macro-add-step",
                l.t("Adicionar Passo", "Add Step"),
                Some(Icon::Plus),
            )
            .on_click(cx.listener(|this, _, _, cx| this.add_macro_step(cx))),
        );

        let steps_view = if self.macro_steps.is_empty() {
            empty_state_inline(
                Icon::CircleDot,
                l.t("Macro vazia", "Empty macro slot"),
                l.t(
                    "Clique em \"Gravar ao Vivo\" e digite normalmente, ou adicione passos acima.",
                    "Click Live Record and type normally, or add manual steps above.",
                ),
                None,
                accent,
            )
        } else {
            let len = self.macro_steps.len();
            let mut col = div().flex().flex_col().gap(px(6.0)).w_full();
            for (idx, step) in self.macro_steps.iter().enumerate() {
                let desc = match step {
                    MacroStep::Tap { keycode } => format!("Tap   · {}", keycodes::label(*keycode)),
                    MacroStep::Down { keycode } => format!("Down  · {}", keycodes::label(*keycode)),
                    MacroStep::Up { keycode } => format!("Up    · {}", keycodes::label(*keycode)),
                    MacroStep::Delay { delay_ms } => format!("Delay · {delay_ms} ms"),
                    MacroStep::Text { text } => format!("Text  · \"{text}\""),
                };

                let mut controls = div().flex().items_center().gap(px(4.0));
                if idx > 0 {
                    controls = controls.child(
                        icon_button(
                            format!("mstep-up-{idx}"),
                            Icon::ChevronUp,
                            13.0,
                            text_primary(),
                            false,
                        )
                        .w(px(26.0))
                        .h(px(26.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if idx > 0 && idx < this.macro_steps.len() {
                                this.macro_steps.swap(idx - 1, idx);
                                cx.notify();
                            }
                        })),
                    );
                }
                if idx + 1 < len {
                    controls = controls.child(
                        icon_button(
                            format!("mstep-dn-{idx}"),
                            Icon::ChevronDown,
                            13.0,
                            text_primary(),
                            false,
                        )
                        .w(px(26.0))
                        .h(px(26.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if idx + 1 < this.macro_steps.len() {
                                this.macro_steps.swap(idx, idx + 1);
                                cx.notify();
                            }
                        })),
                    );
                }
                controls = controls.child(
                    icon_button(
                        format!("mstep-del-{idx}"),
                        Icon::Trash,
                        13.0,
                        red_danger(),
                        false,
                    )
                    .w(px(26.0))
                    .h(px(26.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if idx < this.macro_steps.len() {
                            this.macro_steps.remove(idx);
                            cx.notify();
                        }
                    })),
                );

                col = col.child(
                    well_box()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .w_full()
                        .px(px(12.0))
                        .py(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .text_size(px(type_scale::CAPTION))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_muted())
                                        .child(format!("{idx:02}.")),
                                )
                                .child(
                                    div()
                                        .text_size(px(type_scale::BODY))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary())
                                        .child(desc),
                                ),
                        )
                        .child(controls),
                );
            }
            col
        };

        let mem_badge = if buf_cap > 0 {
            let over = total_used > buf_cap;
            badge(
                format!("{}: {total_used}/{buf_cap} B", l.t("Memória", "Memory")),
                if over {
                    red_danger()
                } else if total_used * 100 / buf_cap.max(1) > 80 {
                    amber_warn()
                } else {
                    green_ok()
                },
            )
        } else {
            badge(format!("{}: {total_used} B", l.t("Uso", "Used")), accent)
        };

        let rec_btn = if self.macro_recording {
            danger_button(
                "macro-rec",
                l.t("Parar Gravação", "Stop Recording"),
                Some(Icon::CircleDot),
            )
        } else {
            secondary_button(
                "macro-rec",
                l.t("Gravar ao Vivo", "Live Record"),
                Some(Icon::CircleDot),
            )
        }
        .on_click(cx.listener(|this, _, window, cx| this.toggle_macro_recording(window, cx)));

        let header_actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(mem_badge)
            .child(rec_btn)
            .child(
                accent_soft_button("macro-save", l.t("Salvar Slot", "Save Slot"), Some(Icon::Save), accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.macro_recording = false;
                        this.sampler.send(DeviceCommand::SetMacroSlot {
                            index: this.macro_slot,
                            steps: this.macro_steps.clone(),
                        });
                        cx.notify();
                    })),
            )
            .child(
                danger_button("macro-clear", l.t("Limpar", "Clear"), Some(Icon::Trash)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.macro_recording = false;
                        this.macro_steps.clear();
                        this.sampler.send(DeviceCommand::SetMacroSlot {
                            index: this.macro_slot,
                            steps: Vec::new(),
                        });
                        cx.notify();
                    }),
                ),
            );

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(slots)
            .child(add_row);

        if self.macro_recording {
            body = body.child(div().flex().child(badge(
                l.t(
                    "Gravando teclas e atrasos ao vivo… digite no teclado e clique em Parar Gravação.",
                    "Recording keystrokes & delays live… type on your keyboard, then click Stop Recording.",
                ),
                red_danger(),
            )));
        }

        if self.macro_picker_open && matches!(self.macro_step_kind.as_str(), "tap" | "down" | "up")
        {
            body = body.child(well_box().p(px(12.0)).child(keycode_picker(
                l,
                self.pick_tab,
                &self.input_keycode_search,
                &self.keycode_search,
                accent,
                cx,
            )));
        }

        body = body.child(steps_view);

        card(
            l.t("Macros Onboard (16 Slots)", "Onboard Macros (16 Slots)"),
            Some(
                l.t(
                    "Macros ficam armazenadas na memória interna do teclado e são compartilhadas por todos os perfis.",
                    "Macros live in the keyboard's onboard memory and are shared across every profile.",
                )
                .to_string(),
            ),
            Some(header_actions.into_any_element()),
            body.into_any_element(),
        )
    }
}
