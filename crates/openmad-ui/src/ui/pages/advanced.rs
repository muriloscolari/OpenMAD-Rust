//! Advanced keys page: Rappy Snappy, SOCD (4 priority modes), Hold/Click visual picker, DKS 4x4 matrix, and Toggle.

use crate::app::{AdvPickTarget, AdvSubTab, OpenMadApp};
use crate::theme::{
    amber_warn, bg_elevated, bg_hover, border_strong, border_subtle, contrast_on, green_ok,
    text_muted, text_primary, text_secondary, type_scale, R_SM,
};
use crate::ui::components::{
    accent_soft_button, badge, card, compact_chip_button, danger_button, keycode_picker,
    primary_button, secondary_button, segmented, toggle_row, well_box,
};
use crate::ui::icons::Icon;
use crate::widgets::slider::slider_row;
use gpui::{Context, Div, FontWeight, Hsla, SharedString, div, prelude::*, px};
use openmad_core::features::{AdvancedKey, Dks};
use openmad_core::keycodes;
use openmad_core::protocol::AdvancedKeyMode;
use openmad_core::sampler::DeviceCommand;

impl OpenMadApp {
    fn key_label_at(&self, r: u8, c: u8) -> String {
        if let Some(ref cfg) = self.snap.config {
            let cols = self.snap.board.cols.max(1);
            let dec = keycodes::decode_keymap(&cfg.keymap, self.layer, self.snap.board.rows, cols);
            if let Some(&kc) = dec.get(r as usize).and_then(|row| row.get(c as usize)) {
                return format!("{} ({r},{c})", keycodes::label(kc));
            }
        }
        format!("({r},{c})")
    }

    pub fn view_advanced_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let sub_items = [
            (AdvSubTab::RappySnappy, "Rappy Snappy"),
            (AdvSubTab::Socd, "SOCD"),
            (AdvSubTab::HoldClick, "Hold / Click"),
            (AdvSubTab::Dks, "DKS"),
            (AdvSubTab::Toggle, "Toggle"),
        ];
        let app_sub = cx.entity().clone();
        let sub_bar = segmented("adv-sub", &sub_items, self.adv_sub, accent, move |a, _, cx| {
            app_sub.update(cx, |this, cx| {
                this.adv_sub = a;
                this.adv_pick_target = None;
                cx.notify();
            });
        });

        let mut slot_row = div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .flex_wrap()
            .child(
                div()
                    .text_size(px(type_scale::CAPTION + 0.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text_secondary())
                    .mr(px(4.0))
                    .child("Slot:"),
            );

        for i in 0..16usize {
            let occupied = self.snap.config.as_ref().is_some_and(|c| match self.adv_sub {
                AdvSubTab::RappySnappy => c
                    .advanced_keys
                    .get(i)
                    .is_some_and(|ak| ak.mode == AdvancedKeyMode::Rs),
                AdvSubTab::Socd => c.advanced_keys.get(i).is_some_and(|ak| {
                    matches!(
                        ak.mode,
                        AdvancedKeyMode::Socd
                            | AdvancedKeyMode::SocdKey1
                            | AdvancedKeyMode::SocdKey2
                            | AdvancedKeyMode::SocdBalance
                    )
                }),
                AdvSubTab::HoldClick => c.tap_dance.get(i).is_some_and(|td| td.is_active()),
                AdvSubTab::Dks => c.dks.get(i).is_some_and(|d| !d.is_empty()),
                AdvSubTab::Toggle => false,
            });
            let slot_lbl = if occupied { format!("{i}•") } else { format!("{i}") };
            slot_row = slot_row.child(
                compact_chip_button(format!("adv-slot-{i}"), slot_lbl, self.adv_slot == i, accent)
                    .on_click(cx.listener(move |this, _, _, cx| this.select_adv_slot(i, cx))),
            );
        }

        let editor = match self.adv_sub {
            AdvSubTab::RappySnappy | AdvSubTab::Socd => self.view_adv_pair_editor(accent, cx),
            AdvSubTab::HoldClick => self.view_adv_hold_click(accent, cx),
            AdvSubTab::Dks => self.view_adv_dks(accent, cx),
            AdvSubTab::Toggle => card(
                "Toggle Switch (TGL)",
                None,
                Some(
                    badge(
                        l.t("Não suportado no firmware", "Unsupported in firmware"),
                        amber_warn(),
                    )
                    .into_any_element(),
                ),
                div()
                    .text_size(px(type_scale::BODY))
                    .text_color(text_muted())
                    .child(l.t(
                        "TGL não é suportado pelo firmware DuckBread (protocolo v9).",
                        "TGL is not supported by DuckBread firmware protocol v9.",
                    ))
                    .into_any_element(),
            ),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(div().flex().child(sub_bar))
            .child(slot_row)
            .child(editor)
    }

    fn view_adv_pair_editor(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let (title, desc) = if self.adv_sub == AdvSubTab::Socd {
            (
                l.t("Editor de Par SOCD", "SOCD Pair Editor"),
                l.t(
                    "Clique nos botões Tecla 1 / Tecla 2 e selecione no teclado acima, depois escolha o modo de prioridade.",
                    "Click Key 1 / Key 2 below, click keys on the keyboard above, and pick a priority mode.",
                ),
            )
        } else {
            (
                l.t("Editor Rappy Snappy (RS)", "Rappy Snappy (RS) Pair Editor"),
                l.t(
                    "Compara duas teclas e ativa apenas a que estiver pressionada mais fundo no momento.",
                    "Monitors two keys and prioritizes whichever key is currently pressed deeper.",
                ),
            )
        };

        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                accent_soft_button("adv-save-pair", l.t("Salvar Par", "Save Pair"), Some(Icon::Save), accent)
                    .on_click(cx.listener(|this, _, _, cx| this.save_advanced_key(cx))),
            )
            .child(
                danger_button("adv-clear-pair", l.t("Limpar Slot", "Clear Slot"), Some(Icon::Trash))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ram_dirty = true;
                        this.sampler
                            .send(DeviceCommand::SetAdvancedKey(AdvancedKey::empty(this.adv_slot)));
                        cx.notify();
                    })),
            );

        let k1_picking = self.adv_pick_target == Some(AdvPickTarget::Key1);
        let k2_picking = self.adv_pick_target == Some(AdvPickTarget::Key2);
        let k1_r = self.adv_k1_r.parse::<u8>().unwrap_or(0);
        let k1_c = self.adv_k1_c.parse::<u8>().unwrap_or(0);
        let k2_r = self.adv_k2_r.parse::<u8>().unwrap_or(0);
        let k2_c = self.adv_k2_c.parse::<u8>().unwrap_or(0);

        let k1_label = if k1_picking {
            l.t("Clique no teclado acima…", "Click key above…").to_string()
        } else {
            self.key_label_at(k1_r, k1_c)
        };
        let k2_label = if k2_picking {
            l.t("Clique no teclado acima…", "Click key above…").to_string()
        } else {
            self.key_label_at(k2_r, k2_c)
        };

        let k1_btn = if k1_picking {
            primary_button("adv-k1", k1_label, Some(Icon::Keyboard), accent)
        } else {
            secondary_button("adv-k1", k1_label, Some(Icon::Keyboard))
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.adv_pick_target = if k1_picking { None } else { Some(AdvPickTarget::Key1) };
            cx.notify();
        }));

        let k2_btn = if k2_picking {
            primary_button("adv-k2", k2_label, Some(Icon::Keyboard), accent)
        } else {
            secondary_button("adv-k2", k2_label, Some(Icon::Keyboard))
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.adv_pick_target = if k2_picking { None } else { Some(AdvPickTarget::Key2) };
            cx.notify();
        }));

        let pair_row = div()
            .flex()
            .items_center()
            .gap(px(18.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(7.0)).h(px(7.0)).rounded(px(999.0)).bg(accent))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t("Tecla 1", "Key 1")),
                            ),
                    )
                    .child(k1_btn),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(7.0)).h(px(7.0)).rounded(px(999.0)).bg(green_ok()))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t("Tecla 2", "Key 2")),
                            ),
                    )
                    .child(k2_btn),
            );

        let mut body = div().flex().flex_col().gap(px(12.0)).w_full().child(pair_row);

        if self.adv_sub == AdvSubTab::Socd {
            let socd_modes = [
                (
                    AdvancedKeyMode::Socd,
                    l.t("Última Tecla (Last Input)", "Last Input Priority"),
                ),
                (
                    AdvancedKeyMode::SocdKey1,
                    l.t("Prioridade Tecla 1", "Key 1 Priority"),
                ),
                (
                    AdvancedKeyMode::SocdKey2,
                    l.t("Prioridade Tecla 2", "Key 2 Priority"),
                ),
                (
                    AdvancedKeyMode::SocdBalance,
                    l.t("Neutro (Anula Ambas)", "Neutral (Cancel Out)"),
                ),
            ];
            let active_socd = match self.adv_mode {
                AdvancedKeyMode::Socd
                | AdvancedKeyMode::SocdKey1
                | AdvancedKeyMode::SocdKey2
                | AdvancedKeyMode::SocdBalance => self.adv_mode,
                _ => AdvancedKeyMode::Socd,
            };
            let app_socd = cx.entity().clone();
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .text_color(text_secondary())
                            .child(l.t("Modo SOCD:", "SOCD Mode:")),
                    )
                    .child(segmented("socd-mode", &socd_modes, active_socd, accent, move |m, _, cx| {
                        app_socd.update(cx, |this, cx| {
                            this.adv_mode = m;
                            cx.notify();
                        });
                    })),
            );
        }

        let app_apc = cx.entity().clone();
        let app_rt = cx.entity().clone();
        body = body
            .child(slider_row(
                "adv-apc",
                l.t("Limiar", "Threshold"),
                0.10,
                3.50,
                self.adv_apc.min(3.50),
                0.05,
                format!("{:.2} mm", self.adv_apc),
                accent,
                self.active_slider.clone(),
                move |v, _, cx| {
                    app_apc.update(cx, |this, cx| {
                        this.adv_apc = (v * 20.0).round() / 20.0;
                        cx.notify();
                    });
                },
            ))
            .child(toggle_row(
                "adv-rt",
                l.t("Rapid Trigger no par", "Rapid Trigger on Pair"),
                None,
                self.adv_rt,
                accent,
                move |v, _, cx| {
                    app_rt.update(cx, |this, cx| {
                        this.adv_rt = v;
                        cx.notify();
                    });
                },
            ));

        card(title, Some(desc.to_string()), Some(actions.into_any_element()), body.into_any_element())
    }

    fn view_adv_hold_click(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let tap_kc = crate::app::parse_u16_hex_or_dec(&self.mt_tap).unwrap_or(0);
        let hold_kc = crate::app::parse_u16_hex_or_dec(&self.mt_hold).unwrap_or(0);
        let timer_ms = self.mt_timer.parse::<f32>().unwrap_or(200.0).clamp(10.0, 1000.0);
        let picking_tap = self.adv_pick_target == Some(AdvPickTarget::MtTap);
        let picking_hold = self.adv_pick_target == Some(AdvPickTarget::MtHold);

        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                accent_soft_button("mt-save", l.t("Salvar Slot MT", "Save Slot"), Some(Icon::Save), accent)
                    .on_click(cx.listener(|this, _, _, cx| this.save_tap_dance(cx))),
            )
            .child(
                danger_button("mt-clear", l.t("Limpar Slot", "Clear Slot"), Some(Icon::Trash))
                    .on_click(cx.listener(|this, _, _, cx| this.clear_tap_dance(cx))),
            );

        let tap_lbl = format!("{} ({tap_kc:#06x})", keycodes::label(tap_kc));
        let hold_lbl = format!("{} ({hold_kc:#06x})", keycodes::label(hold_kc));

        let tap_btn = if picking_tap {
            primary_button("mt-pick-tap", tap_lbl, None, accent)
        } else {
            secondary_button("mt-pick-tap", tap_lbl, None)
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.adv_pick_target = if picking_tap { None } else { Some(AdvPickTarget::MtTap) };
            cx.notify();
        }));

        let hold_btn = if picking_hold {
            primary_button("mt-pick-hold", hold_lbl, None, accent)
        } else {
            secondary_button("mt-pick-hold", hold_lbl, None)
        }
        .on_click(cx.listener(move |this, _, _, cx| {
            this.adv_pick_target = if picking_hold { None } else { Some(AdvPickTarget::MtHold) };
            cx.notify();
        }));

        let app_tm = cx.entity().clone();
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(18.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t("Toque Rápido (Tap)", "Quick Tap")),
                            )
                            .child(tap_btn),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t("Segurar (Hold)", "Hold")),
                            )
                            .child(hold_btn),
                    ),
            )
            .child(slider_row(
                "mt-timer",
                l.t("Tempo Hold (ms)", "Hold Timer (ms)"),
                10.0,
                1000.0,
                timer_ms,
                10.0,
                format!("{timer_ms:.0} ms"),
                accent,
                self.active_slider.clone(),
                move |v, _, cx| {
                    app_tm.update(cx, |this, cx| {
                        this.mt_timer = format!("{}", v.round() as u16);
                        cx.notify();
                    });
                },
            ));

        if picking_tap || picking_hold {
            body = body.child(
                well_box()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .p(px(12.0))
                    .child(div().flex().child(badge(
                        if picking_tap {
                            l.t("Escolha o keycode para Tap:", "Pick Tap keycode:")
                        } else {
                            l.t("Escolha o keycode para Hold:", "Pick Hold keycode:")
                        },
                        accent,
                    )))
                    .child(keycode_picker(
                        l,
                        self.pick_tab,
                        &self.input_keycode_search,
                        &self.keycode_search,
                        accent,
                        cx,
                    )),
            );
        }

        card(
            "Hold / Click (Tap Dance / MT)",
            Some(
                l.t(
                    "Executa uma tecla no toque rápido e outra ao segurar. Clique nos botões acima para escolher visualmente.",
                    "Fires one keycode on quick tap and another when held past the timer. Click either button above to pick visually.",
                )
                .to_string(),
            ),
            Some(actions.into_any_element()),
            body.into_any_element(),
        )
    }

    fn view_adv_dks(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let zones = [
            ("↓ 1.00mm", l.t("Descida rasa", "Shallow down")),
            ("↓ 3.00mm", l.t("Fundo", "Bottom out")),
            ("↑ 3.00mm", l.t("Retorno fundo", "Early release")),
            ("↑ 1.00mm", l.t("Retorno topo", "Top release")),
        ];

        let mut header_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .child(
                div()
                    .w(px(156.0))
                    .flex_shrink_0()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_muted())
                    .child(l.t("Ação / Keycode", "Action / Keycode")),
            );
        for (z_mm, z_tip) in zones {
            header_row = header_row.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary())
                            .child(z_mm),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(text_muted())
                            .child(z_tip),
                    ),
            );
        }

        let mut matrix = div().flex().flex_col().gap(px(7.0)).w_full().child(header_row);
        let mut active_dks_pick: Option<usize> = None;

        for (i, act) in self.dks_draft.actions.iter().enumerate() {
            let kc = act.keycode();
            let picking = self.adv_pick_target == Some(AdvPickTarget::Dks(i));
            if picking {
                active_dks_pick = Some(i);
            }
            let lbl = if kc == 0 {
                format!("#{i} · —")
            } else {
                format!("#{i} · {}", keycodes::label(kc))
            };
            let pick_btn = if picking {
                primary_button(format!("dks-row-{i}"), lbl, None, accent)
            } else {
                secondary_button(format!("dks-row-{i}"), lbl, None)
            }
            .w(px(156.0))
            .flex_shrink_0()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.adv_pick_target = if picking { None } else { Some(AdvPickTarget::Dks(i)) };
                cx.notify();
            }));

            let mut r_row = div().flex().items_center().gap(px(8.0)).w_full().child(pick_btn);
            for col_bit in 0..4usize {
                let on = ((act.status >> col_bit) & 1) != 0;
                r_row = r_row.child(
                    div()
                        .id(SharedString::from(format!("dks-cell-{i}-{col_bit}")))
                        .flex_1()
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(R_SM))
                        .bg(if on { accent } else { bg_elevated() })
                        .border_1()
                        .border_color(if on { accent } else { border_subtle() })
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if on { contrast_on(accent) } else { text_muted() })
                        .cursor_pointer()
                        .when(!on, |el| {
                            el.hover(|h| h.bg(bg_hover()).border_color(border_strong()))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if i < 4 && col_bit < 4 {
                                this.dks_draft.actions[i].status ^= 1 << col_bit;
                                cx.notify();
                            }
                        }))
                        .child(if on { "●" } else { "+" }),
                );
            }
            matrix = matrix.child(r_row);
        }

        let mut body = div().flex().flex_col().gap(px(14.0)).w_full().child(matrix);
        if let Some(row_idx) = active_dks_pick {
            body = body.child(
                well_box()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .p(px(12.0))
                    .child(div().flex().child(badge(
                        format!(
                            "{} #{row_idx}",
                            l.t("Escolha a tecla para Ação", "Pick keycode for Action")
                        ),
                        accent,
                    )))
                    .child(keycode_picker(
                        l,
                        self.pick_tab,
                        &self.input_keycode_search,
                        &self.keycode_search,
                        accent,
                        cx,
                    )),
            );
        }

        let actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                accent_soft_button("dks-save", l.t("Salvar Slot DKS", "Save DKS Slot"), Some(Icon::Save), accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dks_draft.index = this.adv_slot;
                        this.ram_dirty = true;
                        this.sampler
                            .send(DeviceCommand::SetDks(this.dks_draft.clone()));
                        cx.notify();
                    })),
            )
            .child(
                danger_button("dks-clear", l.t("Limpar Slot", "Clear Slot"), Some(Icon::Trash))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dks_draft = Dks::empty(this.adv_slot);
                        this.ram_dirty = true;
                        this.sampler
                            .send(DeviceCommand::SetDks(this.dks_draft.clone()));
                        cx.notify();
                    })),
            );

        card(
            "Dynamic Key Stroke (DKS)",
            Some(
                l.t(
                    "Dispara até 4 ações em pontos distintos do curso. Clique no slot à esquerda para escolher a tecla e nos quadrados para marcar os pontos.",
                    "Triggers up to 4 actions across key travel points. Click a left slot to pick its keycode and toggle trigger cells across the 4 travel points.",
                )
                .to_string(),
            ),
            Some(actions.into_any_element()),
            body.into_any_element(),
        )
    }
}
