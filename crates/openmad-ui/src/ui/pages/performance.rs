//! Performance page: live travel gauge & oscilloscope, presets, actuation, Rapid Trigger, deadband, calibration & hardware flags.

use crate::app::{OpenMadApp, PerfSubTab};
use crate::theme::{
    amber_warn, cyan_rt, green_ok, rgb8, text_muted, text_primary, text_secondary, type_scale,
};
use crate::ui::components::{
    accent_soft_button, badge, card, secondary_button, segmented, toggle_row, toggle_switch,
};
use crate::ui::icons::Icon;
use crate::widgets::gauge::render_travel_gauge;
use crate::widgets::slider::slider_row;
use crate::widgets::travel_trace::render_travel_trace;
use gpui::{Context, Div, FontWeight, Hsla, div, prelude::*, px};
use openmad_core::keycodes;
use openmad_core::sampler::DeviceCommand;

impl OpenMadApp {
    pub fn view_performance_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let sub_items = [
            (
                PerfSubTab::Travel,
                l.t("Curso & Rapid Trigger", "Travel & Rapid Trigger"),
            ),
            (PerfSubTab::Calibration, l.t("Calibração", "Calibration")),
            (
                PerfSubTab::Performance,
                l.t("Modos & Recursos", "Features & Modes"),
            ),
        ];

        let app_sub = cx.entity().clone();
        let sub_bar = segmented("perf-sub", &sub_items, self.perf_sub, accent, move |s, _, cx| {
            app_sub.update(cx, |this, cx| {
                this.perf_sub = s;
                this.sync_focus_polling();
                cx.notify();
            });
        });

        let body = match self.perf_sub {
            PerfSubTab::Travel => self.view_perf_travel(accent, cx),
            PerfSubTab::Calibration => self.view_perf_calibration(accent, cx),
            PerfSubTab::Performance => self.view_perf_modes(accent, cx),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(div().flex().child(sub_bar))
            .child(body)
    }

    fn view_perf_travel(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let deepest = self
            .snap
            .trip_mm
            .iter()
            .enumerate()
            .filter(|(i, &mm)| {
                mm > 0.04 && self.snap.populated.get(*i).copied().unwrap_or(true)
            })
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i);
        let focus_idx = deepest
            .or_else(|| self.selected_keys.iter().next().copied())
            .unwrap_or(0);

        let live_mm = self.snap.trip_mm.get(focus_idx).copied().unwrap_or(0.0);
        let peak_mm = self.snap.peak_mm.get(focus_idx).copied().unwrap_or(0.0);
        let focus_name = self
            .snap
            .config
            .as_ref()
            .and_then(|c| {
                let cols = self.snap.board.cols.max(1);
                let r = focus_idx / cols;
                let c_col = focus_idx % cols;
                let decoded =
                    keycodes::decode_keymap(&c.keymap, self.layer, self.snap.board.rows, cols);
                decoded
                    .get(r)
                    .and_then(|row| row.get(c_col))
                    .map(|&kc| keycodes::label(kc))
            })
            .unwrap_or_else(|| format!("#{focus_idx}"));

        let gauge_header_actions = secondary_button(
            "reset-peaks",
            l.t("Zerar Picos", "Reset Peaks"),
            Some(Icon::RotateCcw),
        )
        .on_click(cx.listener(|this, _, _, _| {
            this.sampler.send(DeviceCommand::ResetPeaks);
        }));

        let gauge_body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(28.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .text_size(px(type_scale::CAPTION))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(text_muted())
                                                    .child(l.t("Tecla em foco", "Active key")),
                                            )
                                            .child(badge(focus_name, text_secondary())),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(type_scale::DISPLAY))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .line_height(px(34.0))
                                            .text_color(if live_mm >= self.actuation_mm {
                                                green_ok()
                                            } else {
                                                text_primary()
                                            })
                                            .child(format!("{live_mm:.2} mm")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_size(px(type_scale::CAPTION))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(text_muted())
                                            .child(l.t("Pico registrado", "Recorded peak")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(20.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(accent)
                                            .child(format!("{peak_mm:.2} mm")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                secondary_button(
                                    "preset-typing",
                                    l.t("Digitação (2.0)", "Typing (2.0)"),
                                    None,
                                )
                                .h(px(28.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.apply_perf_preset(2.0, false, 0.30, 0.30, cx);
                                })),
                            )
                            .child(
                                secondary_button("preset-gaming", "Gaming (1.2)", None)
                                    .h(px(28.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.apply_perf_preset(1.2, true, 0.30, 0.30, cx);
                                    })),
                            )
                            .child(
                                secondary_button(
                                    "preset-comp",
                                    l.t("Competitivo (0.4)", "Competitive (0.4)"),
                                    None,
                                )
                                .h(px(28.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.apply_perf_preset(0.4, true, 0.15, 0.15, cx);
                                })),
                            ),
                    ),
            )
            .child(render_travel_gauge(
                live_mm,
                peak_mm,
                self.actuation_mm,
                self.dead_top_mm,
                self.dead_bot_mm,
                accent,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(text_muted())
                            .child("0.00 mm"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(text_secondary())
                            .child(format!(
                                "{}: {:.2} mm",
                                l.t("Ponto de atuação", "Actuation"),
                                self.actuation_mm
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(text_muted())
                            .child("3.50 mm"),
                    ),
            )
            .child(render_travel_trace(
                self.snap.focus_trace.clone(),
                self.actuation_mm,
                self.dead_top_mm,
                self.dead_bot_mm,
                accent,
                l.t(
                    "Pressione qualquer tecla para ver o osciloscópio ao vivo…",
                    "Press any key to see live Hall-effect telemetry…",
                ),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(badge("≤0.80mm", rgb8(46, 173, 250)))
                            .child(badge("≤1.60mm", rgb8(61, 204, 122)))
                            .child(badge("≤2.30mm", rgb8(140, 148, 168)))
                            .child(badge(">2.30mm", amber_warn()))
                            .child(badge("● RT", cyan_rt())),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(text_muted())
                            .child(l.t(
                                "Osciloscópio ao vivo da tecla em foco",
                                "Live focused-key oscilloscope",
                            )),
                    ),
            );

        let gauge_card = card(
            l.t("Medidor de Curso ao Vivo", "Live Travel Gauge"),
            None,
            Some(gauge_header_actions.into_any_element()),
            gauge_body.into_any_element(),
        );

        let app_act = cx.entity().clone();
        let act_card = card(
            l.t("Ponto de Atuação", "Actuation Point"),
            Some(
                l.t(
                    "Distância que a tecla precisa descer para registrar o clique (0.10 mm = ultra sensível, 2.00 mm = padrão).",
                    "Travel distance required to register a keystroke (0.10 mm = ultra-sensitive, 2.00 mm = standard).",
                )
                .to_string(),
            ),
            Some(
                secondary_button(
                    "apply-actuation",
                    l.t("Aplicar na Seleção", "Apply to Selection"),
                    None,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ram_dirty = true;
                    this.sampler.send(DeviceCommand::SetActuation {
                        indices: this.target_indices(),
                        mm: this.actuation_mm,
                    });
                    this.show_toast(
                        format!(
                            "{} {:.2} mm",
                            this.lang.t("Atuação aplicada:", "Actuation applied:"),
                            this.actuation_mm
                        ),
                        false,
                    );
                    cx.notify();
                }))
                .into_any_element(),
            ),
            slider_row(
                "perf-actuation",
                l.t("Atuação", "Actuation"),
                0.10,
                3.50,
                self.actuation_mm.min(3.50),
                0.05,
                format!("{:.2} mm", self.actuation_mm),
                accent,
                self.active_slider.clone(),
                move |v, _, cx| {
                    app_act.update(cx, |this, cx| {
                        this.actuation_mm = (v * 20.0).round() / 20.0;
                        this.ram_dirty = true;
                        this.sampler.send(DeviceCommand::SetActuation {
                            indices: this.target_indices(),
                            mm: this.actuation_mm,
                        });
                        cx.notify();
                    });
                },
            )
            .into_any_element(),
        );

        let app_rt_tog = cx.entity().clone();
        let rt_actions = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(toggle_switch(
                "rt-enable-switch",
                self.rt_enabled,
                accent,
                move |v, _, cx| {
                    app_rt_tog.update(cx, |this, cx| {
                        this.rt_enabled = v;
                        this.ram_dirty = true;
                        this.sampler.send(DeviceCommand::SetRapidTrigger {
                            indices: this.target_indices(),
                            enabled: this.rt_enabled,
                            press_mm: this.rt_press_mm,
                            release_mm: this.rt_release_mm,
                        });
                        cx.notify();
                    });
                },
            ))
            .child(
                secondary_button("apply-rt", l.t("Aplicar na Seleção", "Apply to Selection"), None)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ram_dirty = true;
                        this.sampler.send(DeviceCommand::SetRapidTrigger {
                            indices: this.target_indices(),
                            enabled: this.rt_enabled,
                            press_mm: this.rt_press_mm,
                            release_mm: this.rt_release_mm,
                        });
                        this.show_toast(
                            this.lang
                                .t("Rapid Trigger aplicado", "Rapid Trigger applied"),
                            false,
                        );
                        cx.notify();
                    })),
            );

        let rt_body = if self.rt_enabled {
            let app_rp = cx.entity().clone();
            let app_rr = cx.entity().clone();
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .w_full()
                .child(slider_row(
                    "rt-press",
                    l.t("Sensibilidade Pressionar", "Press Sensitivity"),
                    0.05,
                    2.00,
                    self.rt_press_mm,
                    0.05,
                    format!("{:.2} mm", self.rt_press_mm),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_rp.update(cx, |this, cx| {
                            this.rt_press_mm = (v * 20.0).round() / 20.0;
                            this.ram_dirty = true;
                            this.sampler.send(DeviceCommand::SetRapidTrigger {
                                indices: this.target_indices(),
                                enabled: this.rt_enabled,
                                press_mm: this.rt_press_mm,
                                release_mm: this.rt_release_mm,
                            });
                            cx.notify();
                        });
                    },
                ))
                .child(slider_row(
                    "rt-release",
                    l.t("Sensibilidade Soltar", "Release Sensitivity"),
                    0.05,
                    2.00,
                    self.rt_release_mm,
                    0.05,
                    format!("{:.2} mm", self.rt_release_mm),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_rr.update(cx, |this, cx| {
                            this.rt_release_mm = (v * 20.0).round() / 20.0;
                            this.ram_dirty = true;
                            this.sampler.send(DeviceCommand::SetRapidTrigger {
                                indices: this.target_indices(),
                                enabled: this.rt_enabled,
                                press_mm: this.rt_press_mm,
                                release_mm: this.rt_release_mm,
                            });
                            cx.notify();
                        });
                    },
                ))
        } else {
            div()
                .text_size(px(type_scale::CAPTION + 0.5))
                .text_color(text_muted())
                .child(l.t(
                    "Rapid Trigger está desativado. Ative a chave acima para configurar a sensibilidade dinâmica.",
                    "Rapid Trigger is off. Toggle the switch above to configure dynamic press/release sensitivity.",
                ))
        };

        let rt_card = card(
            "Rapid Trigger",
            Some(
                l.t(
                    "Reinicia a tecla instantaneamente ao começar a soltar, permitindo repetições muito mais rápidas.",
                    "Resets the key immediately as you begin releasing, enabling rapid repeated inputs.",
                )
                .to_string(),
            ),
            Some(rt_actions.into_any_element()),
            rt_body.into_any_element(),
        );

        let app_dt = cx.entity().clone();
        let app_db = cx.entity().clone();
        let db_card = card(
            l.t("Zona Morta (Dead Band)", "Dead Band"),
            Some(
                l.t(
                    "Margem de proteção no repouso (topo) e no fim de curso (fundo) para evitar toques acidentais.",
                    "Safety margin at rest (top) and bottom-out to avoid accidental triggers or chatter.",
                )
                .to_string(),
            ),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .w_full()
                .child(slider_row(
                    "dead-top",
                    l.t("Zona Morta Topo", "Top Dead Zone"),
                    0.0,
                    1.0,
                    self.dead_top_mm,
                    0.05,
                    format!("{:.2} mm", self.dead_top_mm),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_dt.update(cx, |this, cx| {
                            this.dead_top_mm = (v * 20.0).round() / 20.0;
                            this.ram_dirty = true;
                            this.sampler.send(DeviceCommand::SetDeadBand(
                                openmad_core::features::DeadBand {
                                    top_mm: this.dead_top_mm,
                                    bottom_mm: this.dead_bot_mm,
                                },
                            ));
                            cx.notify();
                        });
                    },
                ))
                .child(slider_row(
                    "dead-bot",
                    l.t("Zona Morta Fundo", "Bottom Dead Zone"),
                    0.0,
                    1.0,
                    self.dead_bot_mm,
                    0.05,
                    format!("{:.2} mm", self.dead_bot_mm),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_db.update(cx, |this, cx| {
                            this.dead_bot_mm = (v * 20.0).round() / 20.0;
                            this.ram_dirty = true;
                            this.sampler.send(DeviceCommand::SetDeadBand(
                                openmad_core::features::DeadBand {
                                    top_mm: this.dead_top_mm,
                                    bottom_mm: this.dead_bot_mm,
                                },
                            ));
                            cx.notify();
                        });
                    },
                ))
                .into_any_element(),
        );

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(gauge_card)
            .child(act_card)
            .child(rt_card)
            .child(db_card)
    }

    fn view_perf_calibration(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let calibrated = self.snap.populated.iter().filter(|&&p| p).count();
        let total = self.snap.board.total_keys();
        let focus_idx = self.selected_keys.iter().next().copied().unwrap_or(0);
        let live_adc = self.snap.adc_raw.get(focus_idx).copied().unwrap_or(0);
        let live_mm = self.snap.trip_mm.get(focus_idx).copied().unwrap_or(0.0);

        card(
            l.t("Calibração dos Switches", "Switch Calibration"),
            Some(
                l.t(
                    "Clique em \"Iniciar Calibração\", pressione todas as teclas firmemente até o final e clique em \"Finalizar\". O teclado acima mostra o valor ADC bruto de cada sensor.",
                    "Click Start Calibration, press every key fully to bottom-out, then click Finish Calibration. The board above shows live raw ADC readings per switch.",
                )
                .to_string(),
            ),
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(badge(
                        format!("ADC #{focus_idx}: {live_adc} ({live_mm:.2}mm)"),
                        text_secondary(),
                    ))
                    .child(badge(format!("{calibrated} / {total}"), accent))
                    .into_any_element(),
            ),
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    accent_soft_button(
                        "start-cal",
                        l.t("Iniciar Calibração", "Start Calibration"),
                        Some(Icon::Zap),
                        accent,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.request_start_calibration(cx))),
                )
                .child(
                    secondary_button(
                        "finish-cal",
                        l.t("Finalizar Calibração", "Finish Calibration"),
                        Some(Icon::Check),
                    )
                    .on_click(cx.listener(|this, _, _, _| {
                        this.sampler.send(DeviceCommand::FinishCalibration);
                    })),
                )
                .into_any_element(),
        )
    }

    fn view_perf_modes(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let cfg = self.snap.config.as_ref();
        let gm = cfg.map(|c| c.game_mode != 0).unwrap_or(false);
        let bo = cfg.map(|c| c.bottom_optimize != 0).unwrap_or(false);
        let f = cfg.map(|c| c.feature).unwrap_or_default();

        let e_gm = cx.entity().clone();
        let e_bo = cx.entity().clone();
        let e_rgb = cx.entity().clone();
        let e_wasd = cx.entity().clone();
        let e_mac = cx.entity().clone();
        let e_win = cx.entity().clone();
        let e_nkro = cx.entity().clone();

        card(
            l.t("Modos e Recursos de Hardware", "Hardware Modes & Flags"),
            None,
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .w_full()
                .child(toggle_row(
                    "flag-gm",
                    l.t("Modo Jogo (Game Mode)", "Game Mode"),
                    Some(
                        l.t(
                            "Prioriza resposta mínima de latência no controlador.",
                            "Optimizes controller scan loop for minimum gaming latency.",
                        )
                        .to_string(),
                    ),
                    gm,
                    accent,
                    move |v, _, cx| {
                        e_gm.update(cx, |this, cx| {
                            this.ram_dirty = true;
                            this.sampler.send(DeviceCommand::SetGameMode(u8::from(v)));
                            cx.notify();
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-bo",
                    l.t("Otimização de Fim de Curso", "Bottom Optimize"),
                    Some(
                        l.t(
                            "Suaviza a leitura do sensor quando o switch chega ao fundo.",
                            "Stabilizes Hall sensor reading at bottom-out.",
                        )
                        .to_string(),
                    ),
                    bo,
                    accent,
                    move |v, _, cx| {
                        e_bo.update(cx, |this, cx| {
                            this.ram_dirty = true;
                            this.sampler
                                .send(DeviceCommand::SetBottomOptimize(u8::from(v)));
                            cx.notify();
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-rgb-area",
                    l.t("Área RGB", "RGB Area"),
                    Some(
                        l.t(
                            "Habilita iluminação de área secundária no teclado.",
                            "Enables secondary RGB lighting zone.",
                        )
                        .to_string(),
                    ),
                    f.rgb_area != 0,
                    accent,
                    move |v, _, cx| {
                        e_rgb.update(cx, |this, cx| {
                            this.send_feature_update(|ft| ft.rgb_area = u8::from(v), cx);
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-wasd",
                    l.t("Inverter WASD / Setas", "Swap WASD / Arrows"),
                    Some(
                        l.t(
                            "Troca a função física das teclas WASD pelas setas direcionais.",
                            "Swaps WASD keys with arrow keys.",
                        )
                        .to_string(),
                    ),
                    f.wasd_switch != 0,
                    accent,
                    move |v, _, cx| {
                        e_wasd.update(cx, |this, cx| {
                            this.send_feature_update(|ft| ft.wasd_switch = u8::from(v), cx);
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-mac",
                    l.t("Modo macOS", "macOS Mode"),
                    Some(
                        l.t(
                            "Ajusta modificadores (Alt/Cmd) para o padrão Mac.",
                            "Swaps Option/Command modifiers for macOS.",
                        )
                        .to_string(),
                    ),
                    f.mac_switch != 0,
                    accent,
                    move |v, _, cx| {
                        e_mac.update(cx, |this, cx| {
                            this.send_feature_update(|ft| ft.mac_switch = u8::from(v), cx);
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-winlock",
                    l.t("Trava Tecla Windows (Win Lock)", "Win Lock"),
                    Some(
                        l.t(
                            "Desabilita a tecla Super/Windows para evitar acidentes em jogos.",
                            "Disables the Windows/Super key to prevent accidental presses.",
                        )
                        .to_string(),
                    ),
                    f.win_lock != 0,
                    accent,
                    move |v, _, cx| {
                        e_win.update(cx, |this, cx| {
                            this.send_feature_update(|ft| ft.win_lock = u8::from(v), cx);
                        });
                    },
                ))
                .child(toggle_row(
                    "flag-nkro",
                    "NKRO (N-Key Rollover)",
                    Some(
                        l.t(
                            "Permite registrar todas as teclas simultaneamente sem ghosting.",
                            "Allows simultaneous registration of all keys without ghosting.",
                        )
                        .to_string(),
                    ),
                    f.nkro_switch != 0,
                    accent,
                    move |v, _, cx| {
                        e_nkro.update(cx, |this, cx| {
                            this.send_feature_update(|ft| ft.nkro_switch = u8::from(v), cx);
                        });
                    },
                ))
                .into_any_element(),
        )
    }
}
