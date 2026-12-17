//! App Trigger page: per-application automatic profile switching with live foreground watcher and process picker.

use crate::app::{ActivePopover, OpenMadApp};
use crate::theme::{
    amber_warn, red_danger, text_muted, text_primary, text_secondary, type_scale,
};
use crate::ui::components::{
    accent_soft_button, badge, card, dropdown_trigger, empty_state_inline, icon_button,
    secondary_button, segmented, toggle_switch, well_box,
};
use crate::ui::icons::{icon, Icon};
use gpui::{Context, Div, FontWeight, Hsla, div, prelude::*, px};
use openmad_core::paths::switcher_config_path;
use openmad_core::sampler::DeviceCommand;
use openmad_core::switcher::{watcher_backend_name, FallbackMode};

impl OpenMadApp {
    pub fn view_app_trigger_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let cur_default = self
            .switcher_cfg
            .default_profile
            .clone()
            .unwrap_or_else(|| l.t("(Nenhum)", "(None)").to_string());

        let app_tog = cx.entity().clone();
        let status_actions = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(badge(format!("Backend: {}", watcher_backend_name()), accent))
            .child(toggle_switch(
                "switcher-enable",
                self.switcher_cfg.enabled,
                accent,
                move |v, _, cx| {
                    app_tog.update(cx, |this, cx| {
                        this.switcher_cfg.enabled = v;
                        let _ = this.switcher_cfg.save(&switcher_config_path());
                        this.sampler.send(DeviceCommand::ReloadSwitcher);
                        this.sync_tray_state();
                        cx.notify();
                    });
                },
            ));

        let timing_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(type_scale::CAPTION + 0.5))
                            .text_color(text_secondary())
                            .child(l.t("Debounce (ms):", "Debounce (ms):")),
                    )
                    .child(div().w(px(74.0)).child(self.input_debounce.clone()))
                    .child(
                        div()
                            .ml(px(6.0))
                            .text_size(px(type_scale::CAPTION + 0.5))
                            .text_color(text_secondary())
                            .child(l.t("Permanência mín. (ms):", "Min Dwell (ms):")),
                    )
                    .child(div().w(px(74.0)).child(self.input_dwell.clone())),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .text_color(text_secondary())
                            .child(l.t("Perfil Padrão:", "Default Profile:")),
                    )
                    .child(
                        dropdown_trigger("default-prof-btn", cur_default, 150.0).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.active_popover = Some(ActivePopover::DefaultProfile);
                                cx.notify();
                            }),
                        ),
                    ),
            );

        let fallback_modes = [
            (
                FallbackMode::OnClose,
                l.t("Ao fechar o jogo/app", "When app closes"),
            ),
            (
                FallbackMode::OnUnfocus,
                l.t("Ao perder o foco", "On unfocus"),
            ),
            (FallbackMode::Disabled, l.t("Desativado", "Disabled")),
        ];
        let app_fb = cx.entity().clone();
        let mut fallback_row = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(type_scale::CAPTION + 0.5))
                    .text_color(text_secondary())
                    .child(l.t("Voltar ao Padrão:", "Revert to Default:")),
            )
            .child(segmented(
                "fallback-mode",
                &fallback_modes,
                self.switcher_cfg.fallback_mode,
                accent,
                move |m, _, cx| {
                    app_fb.update(cx, |this, cx| this.set_fallback_mode(m, cx));
                },
            ));

        if self.switcher_cfg.fallback_mode != FallbackMode::Disabled
            && self.switcher_cfg.default_profile.is_none()
        {
            fallback_row = fallback_row.child(
                div()
                    .text_size(px(11.0))
                    .text_color(amber_warn())
                    .child(l.t("Defina um Perfil Padrão acima.", "Pick a Default Profile above.")),
            );
        }

        let status_body = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(icon(Icon::AppWindow, 14.0, accent))
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .text_color(text_secondary())
                            .child(l.t("App em foco:", "Foreground App:")),
                    )
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(accent)
                            .child(
                                self.snap
                                    .foreground_exe
                                    .as_deref()
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or("—")
                                    .to_string(),
                            ),
                    ),
            )
            .child(timing_row)
            .child(fallback_row);

        let status_card = card(
            l.t("Troca Automática por App", "Auto-Switcher"),
            Some(
                l.t(
                    "Aplica automaticamente o perfil vinculado ao focar uma janela (sem desgaste de memória flash).",
                    "Automatically switches profiles in RAM when a matching app window gains focus (zero flash wear).",
                )
                .to_string(),
            ),
            Some(status_actions.into_any_element()),
            status_body.into_any_element(),
        );

        let mut proc_chips = div().flex().items_center().gap(px(6.0)).flex_wrap().w_full();
        for (idx, p) in self.processes.iter().take(16).enumerate() {
            let exe = p.exe.clone();
            proc_chips = proc_chips.child(
                secondary_button(format!("proc-chip-{idx}"), p.exe.clone(), Some(Icon::Plus))
                    .h(px(26.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pick_running_process(exe.clone(), cx);
                    })),
            );
        }

        let add_body = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .w_full()
                    .child(div().flex_1().child(self.input_trigger_exe.clone()))
                    .child(
                        secondary_button("browse-exe", l.t("Procurar…", "Browse…"), None)
                            .on_click(cx.listener(|this, _, _, cx| this.browse_trigger_exe(cx))),
                    )
                    .child(div().flex_1().child(self.input_trigger_title.clone()))
                    .child(
                        accent_soft_button(
                            "add-rule-btn",
                            l.t("Adicionar Regra", "Add Rule"),
                            Some(Icon::Plus),
                            accent,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.add_trigger_rule(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        div()
                            .text_size(px(type_scale::CAPTION + 0.5))
                            .text_color(text_secondary())
                            .child(l.t(
                                "Janelas abertas (clique para preencher):",
                                "Running windows (click to fill):",
                            )),
                    )
                    .child(
                        secondary_button(
                            "refresh-procs",
                            l.t("Atualizar Janelas", "Refresh"),
                            Some(Icon::Refresh),
                        )
                        .h(px(26.0))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_processes(cx))),
                    ),
            )
            .child(proc_chips);

        let add_card = card(
            format!(
                "{}{}",
                l.t("Vincular App ao Perfil", "Bind App to Profile"),
                self.selected_profile
                    .as_deref()
                    .map(|p| format!(" ({p})"))
                    .unwrap_or_default()
            ),
            None,
            None,
            add_body.into_any_element(),
        );

        let rules_body = if self.switcher_cfg.rules.is_empty() {
            empty_state_inline(
                Icon::AppWindow,
                l.t("Nenhuma regra configurada", "No rules configured yet"),
                l.t(
                    "Clique em uma janela aberta acima, procure um executável ou digite o nome para vincular um perfil.",
                    "Click a running window above, browse an executable, or type a name to bind a profile.",
                ),
                None,
                accent,
            )
        } else {
            let total = self.switcher_cfg.rules.len();
            let mut col = div().flex().flex_col().gap(px(6.0)).w_full();
            for (i, r) in self.switcher_cfg.rules.iter().enumerate() {
                let title_str = if r.title.is_empty() {
                    "—".to_string()
                } else {
                    r.title.clone()
                };

                let mut controls = div().flex().items_center().gap(px(4.0));
                if i > 0 {
                    controls = controls.child(
                        icon_button(
                            format!("rule-up-{i}"),
                            Icon::ChevronUp,
                            13.0,
                            text_secondary(),
                            true,
                        )
                        .w(px(26.0))
                        .h(px(26.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if i > 0 && i < this.switcher_cfg.rules.len() {
                                this.switcher_cfg.rules.swap(i - 1, i);
                                let _ = this.switcher_cfg.save(&switcher_config_path());
                                this.sampler.send(DeviceCommand::ReloadSwitcher);
                                cx.notify();
                            }
                        })),
                    );
                }
                if i + 1 < total {
                    controls = controls.child(
                        icon_button(
                            format!("rule-dn-{i}"),
                            Icon::ChevronDown,
                            13.0,
                            text_secondary(),
                            true,
                        )
                        .w(px(26.0))
                        .h(px(26.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if i + 1 < this.switcher_cfg.rules.len() {
                                this.switcher_cfg.rules.swap(i, i + 1);
                                let _ = this.switcher_cfg.save(&switcher_config_path());
                                this.sampler.send(DeviceCommand::ReloadSwitcher);
                                cx.notify();
                            }
                        })),
                    );
                }
                controls = controls.child(
                    icon_button(
                        format!("rule-del-{i}"),
                        Icon::Trash,
                        13.0,
                        red_danger(),
                        true,
                    )
                    .w(px(26.0))
                    .h(px(26.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if i < this.switcher_cfg.rules.len() {
                            this.switcher_cfg.rules.remove(i);
                            let _ = this.switcher_cfg.save(&switcher_config_path());
                            this.sync_profile_triggers_from_switcher();
                            this.sampler.send(DeviceCommand::ReloadSwitcher);
                            cx.notify();
                        }
                    })),
                );

                col = col.child(
                    well_box()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .w_full()
                        .px(px(12.0))
                        .py(px(8.0))
                        .child(icon(Icon::AppWindow, 14.0, accent))
                        .child(
                            div()
                                .w(px(180.0))
                                .flex_shrink_0()
                                .text_size(px(type_scale::BODY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary())
                                .truncate()
                                .child(r.exe.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(type_scale::CAPTION + 0.5))
                                .text_color(text_muted())
                                .truncate()
                                .child(title_str),
                        )
                        .child(badge(r.profile.clone(), accent))
                        .child(controls),
                );
            }
            col
        };

        let rules_card = card(
            l.t(
                "Regras Configuradas (ordem de prioridade)",
                "Configured Rules (priority order)",
            ),
            None,
            None,
            rules_body.into_any_element(),
        );

        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(status_card)
            .child(add_card)
            .child(rules_card)
    }
}
