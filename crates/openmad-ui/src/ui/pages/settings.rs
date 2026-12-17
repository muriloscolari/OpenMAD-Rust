//! Settings page: General preferences, GitHub Auto-Updater, and Live RGB LED Gain Calibration.

use crate::app::{ActivePopover, OpenMadApp};
use crate::theme::{
    border_strong, green_ok, rgb8, text_muted, text_primary, text_secondary, type_scale,
};
use crate::ui::components::{
    accent_soft_button, badge, card, dropdown_trigger, primary_button, secondary_button, toggle_row,
};
use crate::ui::icons::Icon;
use crate::widgets::slider::slider_row;
use gpui::{Context, Div, FontWeight, Hsla, SharedString, div, hsla, prelude::*, px};
use openmad_core::paths::settings_path;
use openmad_core::updater::APP_VERSION;

const CALIBRATION_TEST_COLORS: &[[u8; 3]] = &[
    [255, 255, 255],
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [0, 255, 255],
    [255, 0, 255],
];

impl OpenMadApp {
    pub fn view_settings_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let cur_lang = if l.is_pt() {
            "Português (BR)"
        } else {
            "English"
        };

        let app_login = cx.entity().clone();
        let app_tray = cx.entity().clone();
        let general_card = card(
            l.t("Geral", "General"),
            None,
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .w_full()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(type_scale::BODY))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary())
                                        .child(l.t("Idioma da Interface", "Interface Language")),
                                )
                                .child(
                                    div()
                                        .text_size(px(type_scale::CAPTION))
                                        .text_color(text_muted())
                                        .child(l.t(
                                            "Altera imediatamente todos os textos do aplicativo e da bandeja.",
                                            "Immediately switches all UI and system tray labels.",
                                        )),
                                ),
                        )
                        .child(
                            dropdown_trigger("settings-lang-pick", cur_lang, 160.0).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.active_popover = Some(ActivePopover::Language);
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .child(toggle_row(
                    "pref-autostart",
                    l.t("Iniciar junto com o sistema", "Start at login"),
                    Some(
                        l.t(
                            "Abre automaticamente minimizado na bandeja do sistema.",
                            "Launches automatically minimized to the system tray.",
                        )
                        .to_string(),
                    ),
                    self.settings.start_at_login,
                    accent,
                    move |v, _, cx| {
                        app_login.update(cx, |this, cx| this.set_start_at_login(v, cx));
                    },
                ))
                .child(toggle_row(
                    "pref-close-tray",
                    l.t(
                        "Minimizar para a bandeja ao fechar (X)",
                        "Close window to system tray",
                    ),
                    Some(
                        l.t(
                            "Quando ativado, fechar a janela mantém o driver e a troca automática ativos em segundo plano.",
                            "When enabled, closing the window keeps the driver and auto-switcher running in the tray.",
                        )
                        .to_string(),
                    ),
                    self.settings.close_to_tray,
                    accent,
                    move |v, _, cx| {
                        app_tray.update(cx, |this, cx| {
                            this.settings.close_to_tray = v;
                            let _ = this.settings.save(&settings_path());
                            cx.notify();
                        });
                    },
                ))
                .into_any_element(),
        );

        let upd_text = match &self.update_info {
            None => format!("{} v{APP_VERSION}", l.t("Versão instalada:", "Installed version:")),
            Some(Ok(u)) if u.available => format!(
                "{}: v{} ({} v{})",
                l.t("Atualização disponível", "Update available"),
                u.latest,
                l.t("atual", "current"),
                u.current
            ),
            Some(Ok(u)) => format!("{} (v{})", l.t("Atualizado", "Up to date"), u.current),
            Some(Err(e)) => e.clone(),
        };
        let has_upd = matches!(&self.update_info, Some(Ok(u)) if u.available);

        let mut upd_actions = div().flex().items_center().gap(px(8.0)).child(
            secondary_button(
                "check-updates",
                l.t("Verificar Agora", "Check Now"),
                Some(Icon::Refresh),
            )
            .on_click(cx.listener(|this, _, _, cx| this.check_updates(cx))),
        );

        if has_upd {
            let mut btn = primary_button(
                "install-update",
                if self.update_installing {
                    l.t("Baixando…", "Downloading…")
                } else {
                    l.t("Instalar Atualização", "Install Update")
                },
                Some(Icon::Download),
                accent,
            );
            if !self.update_installing {
                btn = btn.on_click(cx.listener(|this, _, _, cx| this.install_update(cx)));
            }
            upd_actions = upd_actions.child(btn);
        }

        let app_chk = cx.entity().clone();
        let updates_card = card(
            l.t("Atualizações", "Updates"),
            None,
            Some(
                badge(
                    format!("v{APP_VERSION}"),
                    if has_upd { accent } else { green_ok() },
                )
                .into_any_element(),
            ),
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .w_full()
                .child(toggle_row(
                    "pref-check-upd",
                    l.t(
                        "Verificar atualizações ao iniciar",
                        "Check for updates on startup",
                    ),
                    None,
                    self.settings.check_updates,
                    accent,
                    move |v, _, cx| {
                        app_chk.update(cx, |this, cx| {
                            this.settings.check_updates = v;
                            let _ = this.settings.save(&settings_path());
                            cx.notify();
                        });
                    },
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .w_full()
                        .child(
                            div()
                                .text_size(px(type_scale::BODY))
                                .text_color(text_secondary())
                                .child(upd_text),
                        )
                        .child(upd_actions),
                )
                .into_any_element(),
        );

        let mut test_swatches = div().flex().items_center().gap(px(8.0)).flex_wrap().child(
            div()
                .text_size(px(type_scale::CAPTION + 0.5))
                .text_color(text_secondary())
                .child(l.t("Cor de teste no teclado:", "Test color on keyboard:")),
        );

        for (idx, &[r, g, b]) in CALIBRATION_TEST_COLORS.iter().enumerate() {
            test_swatches = test_swatches.child(
                div()
                    .id(SharedString::from(format!("cal-swatch-{idx}")))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(999.0))
                    .bg(rgb8(r, g, b))
                    .border_1()
                    .border_color(border_strong())
                    .cursor_pointer()
                    .hover(|h| h.border_color(hsla(0.0, 0.0, 1.0, 1.0)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.preview_led_color([r, g, b], cx);
                    })),
            );
        }

        if self.led_preview_restore.is_some() {
            test_swatches = test_swatches.child(
                secondary_button(
                    "restore-led-preview",
                    l.t("Restaurar Iluminação", "Restore Lighting"),
                    None,
                )
                .h(px(26.0))
                .on_click(cx.listener(|this, _, _, cx| this.restore_led_preview(cx))),
            );
        }

        let app_gr = cx.entity().clone();
        let app_gg = cx.entity().clone();
        let app_gb = cx.entity().clone();

        let gain_card = card(
            l.t(
                "Calibração de Cor dos LEDs (Ganho RGB)",
                "LED Channel Color Calibration (Gain)",
            ),
            Some(
                l.t(
                    "Equilibra o balanço de branco dos LEDs em tempo real. Use uma cor de teste abaixo (ex.: Branco ou Amarelo) enquanto ajusta os canais.",
                    "Balances LED white point in real time. Pick a test color below (e.g. White or Yellow) while tuning channel sliders.",
                )
                .to_string(),
            ),
            None,
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .w_full()
                .child(test_swatches)
                .child(slider_row(
                    "gain-r",
                    l.t("Ganho Vermelho", "Red Gain"),
                    0.1,
                    1.0,
                    self.settings.led_gain[0],
                    0.01,
                    format!("{:.2}", self.settings.led_gain[0]),
                    rgb8(255, 69, 58),
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_gr.update(cx, |this, cx| this.set_gain_channel(0, v, cx));
                    },
                ))
                .child(slider_row(
                    "gain-g",
                    l.t("Ganho Verde", "Green Gain"),
                    0.1,
                    1.0,
                    self.settings.led_gain[1],
                    0.01,
                    format!("{:.2}", self.settings.led_gain[1]),
                    rgb8(48, 209, 88),
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_gg.update(cx, |this, cx| this.set_gain_channel(1, v, cx));
                    },
                ))
                .child(slider_row(
                    "gain-b",
                    l.t("Ganho Azul", "Blue Gain"),
                    0.1,
                    1.0,
                    self.settings.led_gain[2],
                    0.01,
                    format!("{:.2}", self.settings.led_gain[2]),
                    rgb8(10, 132, 255),
                    self.active_slider.clone(),
                    move |v, _, cx| {
                        app_gb.update(cx, |this, cx| this.set_gain_channel(2, v, cx));
                    },
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .pt(px(2.0))
                        .child(
                            accent_soft_button(
                                "gain-orig",
                                l.t(
                                    "Brilho Máximo Original (1.0, 1.0, 1.0)",
                                    "Original Max Brightness (1.0, 1.0, 1.0)",
                                ),
                                None,
                                accent,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_gain_preset([1.0, 1.0, 1.0], cx);
                            })),
                        )
                        .child(
                            secondary_button(
                                "gain-soft",
                                l.t(
                                    "Balanço Suave (1.0, 0.65, 0.75)",
                                    "Soft White Balance (1.0, 0.65, 0.75)",
                                ),
                                None,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_gain_preset([1.0, 0.65, 0.75], cx);
                            })),
                        ),
                )
                .into_any_element(),
        );

        div()
            .flex()
            .justify_center()
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .w_full()
                    .max_w(px(820.0))
                    .child(general_card)
                    .child(updates_card)
                    .child(gain_card),
            )
    }
}
