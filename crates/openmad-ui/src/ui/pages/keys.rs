//! Keymap remapping page: layer selector, profile keymap sync status, custom HEX input, and categorized keycode grid.

use crate::app::OpenMadApp;
use crate::theme::{amber_warn, green_ok, text_muted, text_secondary, type_scale};
use crate::ui::components::{
    accent_soft_button, badge, card, keycode_picker, secondary_button, segmented,
};
use crate::ui::icons::Icon;
use gpui::{Context, Div, FontWeight, Hsla, div, prelude::*, px};
use openmad_core::keycodes;
use openmad_core::paths::profile_dir;
use openmad_core::profile::{profile_path, Profile};
use openmad_core::sampler::DeviceCommand;

impl OpenMadApp {
    pub fn view_keys_page(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;

        let layer_items = [(0usize, "L0"), (1, "L1"), (2, "L2"), (3, "L3")];
        let app_layer = cx.entity().clone();
        let layer_seg = segmented("km-layer", &layer_items, self.layer, accent, move |layer, _, cx| {
            app_layer.update(cx, |this, cx| {
                this.layer = layer.min(3);
                cx.notify();
            });
        });

        // Selected key badge
        let selected_badge = if let Some(&first_idx) = self.selected_keys.iter().next() {
            let cols = self.snap.board.cols.max(1);
            let r = first_idx / cols;
            let c = first_idx % cols;
            let cur_kc = self
                .snap
                .config
                .as_ref()
                .and_then(|cfg| {
                    let dec =
                        keycodes::decode_keymap(&cfg.keymap, self.layer, self.snap.board.rows, cols);
                    dec.get(r).and_then(|row| row.get(c)).copied()
                })
                .unwrap_or(0);
            let lbl = keycodes::label(cur_kc);
            badge(
                format!("{}: ({r},{c}) → {lbl}", l.t("Atual", "Current")),
                accent,
            )
        } else {
            badge(
                l.t("Selecione uma tecla acima", "Select a key above"),
                text_muted(),
            )
        };

        // Check selected profile's keymap status against live keyboard keymap
        let mut prof_km_diff: Option<usize> = None;
        let mut has_prof_km = false;
        if let (Some(ref prof_name), Some(ref cfg)) = (&self.selected_profile, &self.snap.config) {
            if let Ok(p) = profile_path(&profile_dir(), prof_name) {
                if let Ok(prof) = Profile::load(&p) {
                    if prof.keymap.is_some() {
                        has_prof_km = true;
                        prof_km_diff = prof.keymap_diff_against(
                            &cfg.keymap,
                            self.snap.board.layers,
                            self.snap.board.rows,
                            self.snap.board.cols,
                        );
                    }
                }
            }
        }

        let km_status_badge = if !has_prof_km {
            badge(
                l.t("Perfil sem keymap salvo", "No keymap in profile"),
                text_muted(),
            )
        } else if let Some(0) = prof_km_diff {
            badge(l.t("Keymap sincronizado", "Keymap in sync"), green_ok())
        } else if let Some(n) = prof_km_diff {
            badge(
                format!(
                    "{n} {}",
                    l.t("tecla(s) diferem do perfil", "key(s) differ from profile")
                ),
                amber_warn(),
            )
        } else {
            badge(
                l.t("Layout incompatível", "Incompatible layout"),
                amber_warn(),
            )
        };

        let header_actions = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(selected_badge)
            .child(km_status_badge)
            .child(
                secondary_button(
                    "km-capture",
                    l.t("Capturar p/ Perfil", "Capture to Profile"),
                    Some(Icon::Download),
                )
                .on_click(cx.listener(|this, _, _, cx| this.capture_profile_keymap(cx))),
            )
            .child(
                accent_soft_button(
                    "km-apply-profile",
                    l.t("Aplicar do Perfil (EEPROM)", "Apply Profile Keymap"),
                    Some(Icon::HardDrive),
                    accent,
                )
                .on_click(cx.listener(|this, _, _, _| {
                    if let Some(name) = this.selected_profile.clone() {
                        this.sampler.send(DeviceCommand::ApplyProfileKeymap(name));
                    }
                })),
            );

        let custom_hex_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(type_scale::CAPTION + 0.5))
                    .text_color(text_secondary())
                    .child(l.t("Código HEX personalizado:", "Custom HEX keycode:")),
            )
            .child(div().w(px(110.0)).child(self.input_custom_hex.clone()))
            .child(
                secondary_button("assign-hex", l.t("Atribuir HEX", "Assign HEX"), None)
                    .on_click(cx.listener(|this, _, _, cx| this.assign_custom_hex_keycode(cx))),
            );

        let picker = keycode_picker(
            l,
            self.pick_tab,
            &self.input_keycode_search,
            &self.keycode_search,
            accent,
            cx,
        );

        let body = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .child(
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
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(type_scale::CAPTION + 0.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(text_secondary())
                                    .child(l.t("Camada:", "Layer:")),
                            )
                            .child(layer_seg),
                    )
                    .child(custom_hex_row),
            )
            .child(picker);

        card(
            l.t("Remapear Teclas", "Keymap Assignment"),
            Some(
                l.t(
                    "Clique em uma ou mais teclas acima e escolha a nova função abaixo (grava na EEPROM). Use Capturar/Aplicar para salvar keymaps por perfil.",
                    "Select key(s) on the keyboard above and pick a new keycode below (writes to EEPROM). Use Capture/Apply to manage per-profile keymaps.",
                )
                .to_string(),
            ),
            Some(header_actions.into_any_element()),
            body.into_any_element(),
        )
    }
}
