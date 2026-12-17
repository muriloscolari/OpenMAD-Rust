//! System & Flash page: hardware diagnostics, report + volatile write probe, Flash commit, JSON backup/restore, and factory reset.

use crate::app::OpenMadApp;
use crate::theme::{
    amber_warn, border_subtle, green_ok, text_muted, text_primary, text_secondary, type_scale,
};
use crate::ui::components::{
    accent_soft_button, badge, card, danger_button, secondary_button, toggle_row, well_box,
};
use crate::ui::icons::Icon;
use gpui::{Context, Div, FontWeight, Hsla, div, prelude::*, px};
use openmad_core::sampler::DeviceCommand;

impl OpenMadApp {
    pub fn view_system_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;

        let divider = || div().w(px(1.0)).h(px(30.0)).bg(border_subtle());
        let diag_grid = well_box()
            .flex()
            .items_center()
            .gap(px(16.0))
            .w_full()
            .px(px(16.0))
            .py(px(14.0))
            .child(self.stat_cell(l.t("Placa", "Board"), self.snap.board.name.clone()))
            .child(divider())
            .child(self.stat_cell("Product ID", format!("{:#06x}", self.snap.board.product_id)))
            .child(divider())
            .child(self.stat_cell(
                l.t("Matriz", "Geometry"),
                format!("{} × {}", self.snap.board.rows, self.snap.board.cols),
            ))
            .child(divider())
            .child(self.stat_cell(
                l.t("Protocolo", "Protocol"),
                self.snap
                    .protocol_version
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| "—".into()),
            ))
            .child(divider())
            .child(self.stat_cell(
                "Firmware",
                self.snap
                    .firmware_version
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| "—".into()),
            ));

        let mut actions_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        accent_soft_button(
                            "sys-save-flash",
                            l.t("Salvar na Flash", "Save to Flash"),
                            Some(Icon::HardDrive),
                            accent,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.request_commit_to_flash(cx))),
                    )
                    .child(
                        secondary_button(
                            "sys-export-bak",
                            l.t("Exportar Backup", "Export Backup"),
                            Some(Icon::Download),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.export_backup(cx))),
                    )
                    .child(
                        secondary_button(
                            "sys-restore-bak",
                            l.t("Restaurar Backup", "Restore Backup"),
                            Some(Icon::Upload),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.restore_backup(cx))),
                    ),
            );

        let mut right_actions = div().flex().items_center().gap(px(8.0)).child(
            secondary_button(
                "sys-web-fw",
                l.t("Firmware Web", "Web Firmware"),
                Some(Icon::ExternalLink),
            )
            .on_click(|_, _, _| {
                let _ = open::that("https://hub.fgg.com.cn/");
            }),
        );

        if !self.snap.board.verified && !self.snap.read_only {
            right_actions = right_actions.child(
                secondary_button(
                    "sys-lock-board",
                    l.t("Re-bloquear Escrita", "Lock Read-Only"),
                    Some(Icon::AlertTriangle),
                )
                .on_click(cx.listener(|this, _, _, _| {
                    this.sampler
                        .send(DeviceCommand::LockBoard(this.snap.board.product_id));
                })),
            );
        }
        actions_row = actions_row.child(right_actions);

        let info_card = card(
            l.t("Diagnóstico, Backup e Memória Flash", "Diagnostics, Backup & Flash"),
            Some(
                l.t(
                    "No uso diário os ajustes ficam na RAM do teclado. Use \"Salvar na Flash\" para gravar permanentemente ou exporte um backup JSON completo.",
                    "Daily tweaks apply to volatile RAM. Use Save to Flash to persist across power cycles, or export a full JSON backup.",
                )
                .to_string(),
            ),
            Some(
                badge(
                    if self.snap.board.verified {
                        l.t("Placa Verificada", "Verified Board")
                    } else {
                        l.t("Placa Não Verificada", "Unverified Board")
                    },
                    if self.snap.board.verified {
                        green_ok()
                    } else {
                        amber_warn()
                    },
                )
                .into_any_element(),
            ),
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .w_full()
                .child(diag_grid)
                .child(actions_row)
                .into_any_element(),
        );

        let mut iface_list = well_box()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w_full()
            .p(px(12.0));
        if self.snap.hid_interfaces.is_empty() {
            iface_list = iface_list.child(
                div()
                    .text_size(px(type_scale::CAPTION + 0.5))
                    .text_color(text_muted())
                    .child(l.t(
                        "Nenhuma interface HID 0x373B detectada no momento.",
                        "No 0x373B HID interfaces currently detected.",
                    )),
            );
        } else {
            for iface in &self.snap.hid_interfaces {
                iface_list = iface_list.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(text_secondary())
                        .child(format!(
                            "PID {:#06x} · IF#{} · usage {:#06x}:{:#04x} · {}",
                            iface.product_id,
                            iface.interface_number,
                            iface.usage_page,
                            iface.usage,
                            if iface.product_string.is_empty() {
                                "—"
                            } else {
                                &iface.product_string
                            }
                        )),
                );
            }
        }

        let app_wp = cx.entity().clone();
        let diag_card = card(
            l.t("Relatório de Suporte de Placa", "Board Support & Diagnostic Report"),
            Some(
                l.t(
                    "Gera um arquivo JSON seguro (sem número de série ou perfis pessoais) com leituras do firmware para confirmar suporte a novos modelos.",
                    "Generates a privacy-safe JSON report (no serial number or profiles) with firmware readbacks to verify support for new models.",
                )
                .to_string(),
            ),
            Some(
                accent_soft_button(
                    "run-diag",
                    if self.diag_running {
                        l.t("Gerando Relatório…", "Generating Report…")
                    } else {
                        l.t("Gerar Relatório de Placa", "Generate Board Report")
                    },
                    Some(Icon::ExternalLink),
                    accent,
                )
                .on_click(cx.listener(|this, _, _, cx| this.run_diagnostic(cx)))
                .into_any_element(),
            ),
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .w_full()
                .child(toggle_row(
                    "diag-wp",
                    l.t(
                        "Incluir teste seguro de escrita (Write Probe em RAM)",
                        "Include volatile write probe (RAM only)",
                    ),
                    Some(
                        l.t(
                            "Escreve 1 valor de atuação na tecla 0 em RAM (FlashOp::Normal), confere a leitura e restaura o valor original.",
                            "Writes one actuation value to key 0 in RAM (FlashOp::Normal), reads it back, and restores the original.",
                        )
                        .to_string(),
                    ),
                    self.diag_write_probe,
                    accent,
                    move |v, _, cx| {
                        app_wp.update(cx, |this, cx| {
                            this.diag_write_probe = v;
                            cx.notify();
                        });
                    },
                ))
                .child(iface_list)
                .into_any_element(),
        );

        let danger_card = card(
            l.t(
                "Factory Reset & Recuperação de EEPROM",
                "Factory Reset & EEPROM Recovery",
            ),
            Some(
                l.t(
                    "Digite RESET abaixo para limpar calibração e memória interna, ou restaure apenas o keymap padrão de fábrica.",
                    "Type RESET below to wipe onboard calibration and memory, or reset only the dynamic keymap to factory defaults.",
                )
                .to_string(),
            ),
            None,
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(div().w(px(180.0)).child(self.input_factory_confirm.clone()))
                        .child(
                            danger_button("factory-reset", "Factory Reset", Some(Icon::AlertTriangle))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_factory_reset(cx);
                                })),
                        ),
                )
                .child(
                    danger_button(
                        "reset-keymap",
                        l.t("Resetar Keymap (EEPROM)", "Reset Keymap (EEPROM)"),
                        Some(Icon::RotateCcw),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.request_reset_keymap(cx))),
                )
                .into_any_element(),
        );

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(info_card)
            .child(diag_card)
            .child(danger_card)
    }

    fn stat_cell(&self, label: &'static str, val: String) -> Div {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(text_muted())
                    .child(label),
            )
            .child(
                div()
                    .text_size(px(type_scale::BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_primary())
                    .child(val),
            )
    }
}
