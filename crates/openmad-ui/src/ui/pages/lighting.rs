//! Lighting page: visual effect gallery, GPU-smooth 2D HSV picker, HEX + presets, collapsible RGB sliders, and side lighting.

use crate::app::{ActivePopover, OpenMadApp, COLOR_PRESETS};
use crate::theme::{
    bg_hover, bg_well, border_strong, border_subtle, rgb8, text_muted, text_primary,
    text_secondary, type_scale, with_alpha, R_MD, R_SM,
};
use crate::ui::components::{
    accent_soft_button, card, dropdown_trigger, secondary_button, toggle_row, well_box,
};
use crate::ui::icons::{icon, Icon};
use crate::widgets::color_picker::render_color_picker;
use crate::widgets::slider::{compact_slider_row, slider_row};
use gpui::{Context, Div, FontWeight, Hsla, SharedString, div, hsla, prelude::*, px};
use openmad_core::features::LIGHT_EFFECTS;
use openmad_core::protocol::BRIGHTNESS_MAX;
use openmad_core::sampler::DeviceCommand;

fn effect_icon(id: u8) -> Icon {
    match id {
        0 => Icon::Power,
        1 => Icon::Palette,
        2 | 3 => Icon::Sun,
        4 | 5 | 13 | 26 | 28 | 39 => Icon::Rainbow,
        6 => Icon::Wind,
        7 | 8 | 9 | 11 => Icon::Waves,
        19 | 23 => Icon::Sparkles,
        25 | 30 | 31 | 36 => Icon::Flame,
        _ => Icon::Lightbulb,
    }
}

fn effect_preview_bar(id: u8, active_rgb: [u8; 3]) -> Div {
    let [r, g, b] = active_rgb;
    let c1 = rgb8(r, g, b);
    let swatches: [Hsla; 4] = match id {
        0 => [rgb8(42, 44, 54); 4],
        1 => [
            rgb8(255, 59, 48),
            rgb8(48, 209, 88),
            rgb8(10, 132, 255),
            rgb8(191, 90, 242),
        ],
        4 | 5 | 13 | 19 | 23 | 26 | 28 | 39 => [
            rgb8(255, 69, 58),
            rgb8(255, 214, 10),
            rgb8(48, 209, 88),
            rgb8(10, 132, 255),
        ],
        25 => [
            rgb8(255, 59, 48),
            rgb8(48, 209, 88),
            rgb8(255, 59, 48),
            rgb8(48, 209, 88),
        ],
        30 => [
            rgb8(18, 120, 52),
            rgb8(48, 209, 88),
            rgb8(100, 240, 140),
            rgb8(18, 120, 52),
        ],
        6 => [
            with_alpha(c1, 0.25),
            with_alpha(c1, 0.65),
            c1,
            with_alpha(c1, 0.45),
        ],
        _ => [c1, c1, c1, c1],
    };

    let mut row = div().flex().items_center().gap(px(3.0)).w_full();
    for col in swatches {
        row = row.child(div().flex_1().h(px(2.5)).rounded(px(2.0)).bg(col));
    }
    row
}

impl OpenMadApp {
    pub fn view_lighting_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let pt = l.is_pt();
        let cur_meta = LIGHT_EFFECTS.iter().find(|e| e.id == self.light_draft.effect);
        let has_color = cur_meta.is_none_or(|e| e.has_color);
        let has_speed = cur_meta.is_none_or(|e| e.has_speed);

        let effect_hint = if !has_color {
            l.t(
                "Efeito com cores automáticas — clicar em qualquer cor muda para Cor Fixa.",
                "Auto-spectrum effect — clicking any color switches to Constant Color.",
            )
        } else if self.light_draft.effect == 1 {
            l.t(
                "Modo Personalizado: clicar em uma cor pinta imediatamente as teclas selecionadas.",
                "Per-Key mode: clicking a color immediately paints selected keys.",
            )
        } else {
            l.t(
                "Clique ou arraste no seletor ao lado para aplicar ao vivo no teclado.",
                "Click or drag the color picker to apply live on the keyboard.",
            )
        };

        // Effect gallery (3 columns)
        let mut gallery = div().flex().flex_col().gap(px(6.0)).w_full();
        for chunk in LIGHT_EFFECTS.chunks(3) {
            let mut r = div().flex().items_center().gap(px(6.0)).w_full();
            for eff in chunk {
                let eff_id = eff.id;
                let active = self.light_draft.effect == eff_id;
                let ic_col = if active { accent } else { text_secondary() };
                r = r.child(
                    div()
                        .id(SharedString::from(format!("eff-card-{eff_id}")))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .h(px(50.0))
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(R_MD))
                        .bg(if active {
                            with_alpha(accent, 0.14)
                        } else {
                            bg_well()
                        })
                        .border_1()
                        .border_color(if active { accent } else { border_subtle() })
                        .cursor_pointer()
                        .when(!active, |el| {
                            el.hover(|h| h.bg(bg_hover()).border_color(border_strong()))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.on_light_effect_selected(eff_id, cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(icon(effect_icon(eff_id), 13.0, ic_col))
                                .child(
                                    div()
                                        .text_size(px(type_scale::CAPTION - 0.5))
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active {
                                            text_primary()
                                        } else {
                                            text_secondary()
                                        })
                                        .truncate()
                                        .child(eff.label(pt)),
                                ),
                        )
                        .child(effect_preview_bar(
                            eff_id,
                            [self.light_draft.r, self.light_draft.g, self.light_draft.b],
                        )),
                );
            }
            for _ in chunk.len()..3 {
                r = r.child(div().flex_1());
            }
            gallery = gallery.child(r);
        }

        let app_br = cx.entity().clone();
        let mut left_col = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .flex_1()
            .min_w(px(340.0))
            .child(
                div()
                    .text_size(px(type_scale::BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_primary())
                    .child(l.t("Galeria de Efeitos", "Effect Gallery")),
            )
            .child(gallery)
            .child(div().h(px(4.0)))
            .child(slider_row(
                "light-brightness",
                l.t("Brilho", "Brightness"),
                0.0,
                BRIGHTNESS_MAX as f32,
                self.light_draft.brightness as f32,
                1.0,
                format!("{}/{}", self.light_draft.brightness, BRIGHTNESS_MAX),
                accent,
                self.active_slider.clone(),
                move |v, _, cx| {
                    app_br.update(cx, |this, cx| {
                        this.light_draft.brightness = (v.round() as u8).min(BRIGHTNESS_MAX);
                        this.ram_dirty = true;
                        this.sampler.send(DeviceCommand::SetLight(this.light_draft));
                        cx.notify();
                    });
                },
            ));

        if has_speed {
            let app_sp = cx.entity().clone();
            left_col = left_col.child(slider_row(
                "light-speed",
                l.t("Velocidade", "Speed"),
                1.0,
                255.0,
                self.light_draft.speed.max(1) as f32,
                1.0,
                format!("{}", self.light_draft.speed),
                accent,
                self.active_slider.clone(),
                move |v, _, cx| {
                    app_sp.update(cx, |this, cx| {
                        this.light_draft.speed = (v.round() as u8).max(1);
                        this.ram_dirty = true;
                        this.sampler.send(DeviceCommand::SetLight(this.light_draft));
                        cx.notify();
                    });
                },
            ));
        }

        // Right column: 2D HSV picker + HEX + Swatches + Collapsible fine RGB
        let app_hsv = cx.entity().clone();
        let hsv_picker = render_color_picker(
            self.light_hue,
            self.light_sat,
            self.light_val,
            self.color_drag.clone(),
            move |h, s, v, _, cx| {
                app_hsv.update(cx, |this, cx| this.on_light_hsv_changed(h, s, v, cx));
            },
        );

        let active_swatch = div()
            .w(px(36.0))
            .h(px(36.0))
            .flex_shrink_0()
            .rounded(px(9.0))
            .bg(rgb8(self.light_draft.r, self.light_draft.g, self.light_draft.b))
            .border_1()
            .border_color(border_strong());

        let mut presets = div().flex().items_center().gap(px(6.0)).flex_wrap();
        for (idx, &(r, g, b)) in COLOR_PRESETS.iter().enumerate() {
            let sel =
                self.light_draft.r == r && self.light_draft.g == g && self.light_draft.b == b;
            presets = presets.child(
                div()
                    .id(SharedString::from(format!("preset-swatch-{idx}")))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(999.0))
                    .bg(rgb8(r, g, b))
                    .border_2()
                    .border_color(if sel {
                        hsla(0.0, 0.0, 1.0, 1.0)
                    } else {
                        border_strong()
                    })
                    .cursor_pointer()
                    .hover(|h| h.border_color(hsla(0.0, 0.0, 1.0, 0.9)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_light_color(r, g, b, true, cx);
                    })),
            );
        }

        let mut right_col = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w(px(280.0))
            .flex_shrink_0()
            .child(
                div()
                    .text_size(px(type_scale::BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_primary())
                    .child(l.t("Cor Ativa", "Active Color")),
            )
            .child(hsv_picker)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(active_swatch)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .w(px(110.0))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(text_muted())
                                    .child(l.t("Código HEX", "HEX")),
                            )
                            .child(self.input_light_hex.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(text_muted())
                            .child(l.t("Cores rápidas", "Quick Presets")),
                    )
                    .child(presets),
            )
            .child(
                div()
                    .id("toggle-fine-rgb")
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(R_SM))
                    .cursor_pointer()
                    .hover(|h| h.bg(bg_well()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.lighting_advanced_rgb = !this.lighting_advanced_rgb;
                        cx.notify();
                    }))
                    .child(icon(
                        if self.lighting_advanced_rgb {
                            Icon::ChevronUp
                        } else {
                            Icon::ChevronDown
                        },
                        13.0,
                        text_secondary(),
                    ))
                    .child(
                        div()
                            .text_size(px(type_scale::CAPTION))
                            .text_color(text_secondary())
                            .child(l.t("Ajuste RGB fino", "Fine RGB sliders")),
                    ),
            );

        if self.lighting_advanced_rgb {
            let app_r = cx.entity().clone();
            let app_g = cx.entity().clone();
            let app_b = cx.entity().clone();
            right_col = right_col.child(
                well_box()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .p(px(10.0))
                    .child(compact_slider_row(
                        "light-r",
                        "R",
                        0.0,
                        255.0,
                        self.light_draft.r as f32,
                        1.0,
                        format!("{}", self.light_draft.r),
                        rgb8(255, 69, 58),
                        self.active_slider.clone(),
                        move |v, _, cx| {
                            app_r.update(cx, |this, cx| {
                                this.apply_light_color(
                                    v.round() as u8,
                                    this.light_draft.g,
                                    this.light_draft.b,
                                    true,
                                    cx,
                                );
                            });
                        },
                    ))
                    .child(compact_slider_row(
                        "light-g",
                        "G",
                        0.0,
                        255.0,
                        self.light_draft.g as f32,
                        1.0,
                        format!("{}", self.light_draft.g),
                        rgb8(48, 209, 88),
                        self.active_slider.clone(),
                        move |v, _, cx| {
                            app_g.update(cx, |this, cx| {
                                this.apply_light_color(
                                    this.light_draft.r,
                                    v.round() as u8,
                                    this.light_draft.b,
                                    true,
                                    cx,
                                );
                            });
                        },
                    ))
                    .child(compact_slider_row(
                        "light-b",
                        "B",
                        0.0,
                        255.0,
                        self.light_draft.b as f32,
                        1.0,
                        format!("{}", self.light_draft.b),
                        rgb8(10, 132, 255),
                        self.active_slider.clone(),
                        move |v, _, cx| {
                            app_b.update(cx, |this, cx| {
                                this.apply_light_color(
                                    this.light_draft.r,
                                    this.light_draft.g,
                                    v.round() as u8,
                                    true,
                                    cx,
                                );
                            });
                        },
                    )),
            );
        }

        let paint_label = if self.selected_keys.is_empty() {
            l.t("Pintar Todas as Teclas", "Paint All Keys").to_string()
        } else {
            format!(
                "{} ({})",
                l.t("Pintar Seleção", "Paint Selection"),
                self.selected_keys.len()
            )
        };

        let header_actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                secondary_button("paint-keys", paint_label, Some(Icon::Palette)).on_click(
                    cx.listener(|this, _, _, cx| {
                        let col = [this.light_draft.r, this.light_draft.g, this.light_draft.b];
                        this.paint_selected_keys(col, cx);
                    }),
                ),
            )
            .child(
                secondary_button(
                    "clear-keys-rgb",
                    l.t("Apagar Seleção", "Turn Off Selection"),
                    Some(Icon::Power),
                )
                .on_click(cx.listener(|this, _, _, cx| this.paint_selected_keys([0, 0, 0], cx))),
            )
            .child(
                accent_soft_button(
                    "light-save-flash",
                    l.t("Salvar na Flash", "Save to Flash"),
                    Some(Icon::HardDrive),
                    accent,
                )
                .on_click(cx.listener(|this, _, _, cx| this.request_commit_to_flash(cx))),
            );

        let main_card = card(
            l.t("Iluminação Global", "Global Lighting"),
            Some(effect_hint.to_string()),
            Some(header_actions.into_any_element()),
            div()
                .flex()
                .items_start()
                .gap(px(20.0))
                .w_full()
                .child(left_col)
                .child(right_col)
                .into_any_element(),
        );

        let supports_box = self
            .snap
            .config
            .as_ref()
            .is_none_or(|c| c.capabilities.box_light);

        let box_card = if supports_box {
            let mode_names = [
                format!("0 · {}", l.t("Desligado", "Off")),
                format!("1 · {}", l.t("Cor Fixa", "Constant")),
                format!("2 · {}", l.t("Respiração", "Breathing")),
                format!("3 · {}", l.t("Onda RGB", "RGB Wave")),
                format!("4 · {}", l.t("Arco-Íris", "Rainbow")),
                format!("5 · {}", l.t("Espectro", "Spectrum")),
                format!("6 · {}", l.t("Flutuante", "Floating")),
            ];
            let cur_box = mode_names
                .get(self.box_draft.mode as usize)
                .cloned()
                .unwrap_or_else(|| format!("{} · {}", self.box_draft.mode, l.t("Modo", "Mode")));

            let app_col = cx.entity().clone();
            let app_bb = cx.entity().clone();
            let app_bs = cx.entity().clone();

            let body = div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .w(px(164.0))
                                .text_size(px(type_scale::BODY))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(text_secondary())
                                .child(l.t("Modo da Faixa", "Strip Mode")),
                        )
                        .child(
                            dropdown_trigger("box-mode-trigger", cur_box, 190.0).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.active_popover = Some(ActivePopover::BoxMode);
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .child(toggle_row(
                    "box-colorful",
                    l.t("Modo Colorido (RGB)", "Colorful RGB"),
                    Some(
                        l.t(
                            "Alterna entre cor única e ciclo multicolorido na faixa lateral.",
                            "Switches between single color and multicolor cycle on the side strip.",
                        )
                        .to_string(),
                    ),
                    self.box_draft.colorful != 0,
                    accent,
                    move |on, _, cx| {
                        app_col.update(cx, |this, cx| {
                            this.box_draft.colorful = u8::from(on);
                            this.ram_dirty = true;
                            this.sampler
                                .send(DeviceCommand::SetBoxLight(this.box_draft));
                            cx.notify();
                        });
                    },
                ))
                .child(slider_row(
                    "box-brightness",
                    l.t("Brilho Lateral", "Side Brightness"),
                    0.0,
                    255.0,
                    self.box_draft.brightness as f32,
                    1.0,
                    format!("{}", self.box_draft.brightness),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_bb.update(cx, |this, cx| {
                            this.box_draft.brightness = v.round() as u8;
                            this.ram_dirty = true;
                            this.sampler
                                .send(DeviceCommand::SetBoxLight(this.box_draft));
                            cx.notify();
                        });
                    },
                ))
                .child(slider_row(
                    "box-speed",
                    l.t("Velocidade Lateral", "Side Speed"),
                    0.0,
                    255.0,
                    self.box_draft.speed as f32,
                    1.0,
                    format!("{}", self.box_draft.speed),
                    accent,
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_bs.update(cx, |this, cx| {
                            this.box_draft.speed = v.round() as u8;
                            this.ram_dirty = true;
                            this.sampler
                                .send(DeviceCommand::SetBoxLight(this.box_draft));
                            cx.notify();
                        });
                    },
                ));

            card(
                l.t("Iluminação Lateral / Caixa", "Box / Side Lighting"),
                Some(
                    l.t(
                        "Controla os LEDs secundários/laterais em modelos com faixa externa.",
                        "Controls secondary side/box LEDs on models equipped with side lighting.",
                    )
                    .to_string(),
                ),
                None,
                body.into_any_element(),
            )
        } else {
            card(
                l.t("Iluminação Lateral / Caixa", "Box / Side Lighting"),
                Some(
                    l.t(
                        "Este modelo não reportou LEDs laterais/caixa na leitura de capacidades.",
                        "This board did not report secondary box/side LEDs.",
                    )
                    .to_string(),
                ),
                None,
                div().into_any_element(),
            )
        };

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(main_card)
            .child(box_card)
    }
}
