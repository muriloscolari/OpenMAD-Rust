//! Application shell: sidebar navigation, top header with profile selector & unified Save,
//! collapsible 3D keyboard stage, floating popovers, confirmation & diagnostic modals, and toasts.

use crate::app::{ActivePopover, ConfirmDialog, KeyZone, NavSection, OpenMadApp, PerfSubTab};
use crate::theme::{
    amber_warn, bg_active, bg_base, bg_elevated, bg_header, bg_hover, bg_sidebar, bg_surface,
    bg_well, border_card, border_strong, border_subtle, contrast_on, font_inter, green_ok,
    popover_shadow, red_danger, text_muted, text_primary, text_secondary, type_scale, with_alpha,
    R_LG, R_MD, R_SM,
};
use crate::ui::components::{
    badge, compact_chip_button, danger_button, dropdown_trigger, empty_state, icon_button,
    primary_button, secondary_button, well_box,
};
use crate::ui::icons::{icon, Icon};
use crate::widgets::keyboard::{render_keyboard, BoardViewMode, KeyboardRenderData};
use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, MouseButton, SharedString, Window, div, hsla,
    prelude::*, px, rgba,
};
use openmad_core::diagnostics::DiagnosticOutput;
use openmad_core::protocol::KNOWN_PROTOCOL_VERSION;
use openmad_core::updater::APP_VERSION;

impl OpenMadApp {
    pub fn view_shell(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let accent = self.accent();
        let sidebar = self.view_sidebar(accent, cx);
        let header = self.view_header(accent, cx);
        let body = self.view_body(accent, window, cx);

        let mut root = div()
            .track_focus(&self.root_focus)
            .on_key_down(cx.listener(Self::on_root_key_down))
            .on_key_up(cx.listener(Self::on_root_key_up))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.root_focus, cx);
                }),
            )
            .relative()
            .flex()
            .size_full()
            .bg(bg_base())
            .text_color(text_primary())
            .font_family(font_inter())
            .child(sidebar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .child(header)
                    .child(body),
            );

        // Floating popovers with occluding click-outside backdrop
        if let Some(pop) = self.active_popover {
            let is_centered = matches!(
                pop,
                ActivePopover::BoxMode
                    | ActivePopover::MacroKind
                    | ActivePopover::DefaultProfile
                    | ActivePopover::Language
            );
            if !is_centered {
                let backdrop = div()
                    .id("popover-backdrop")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.active_popover = None;
                            cx.notify();
                        }),
                    );
                root = root.child(backdrop);
            }

            match pop {
                ActivePopover::ProfileSelect => {
                    root = root.child(self.view_profile_select_popover(accent, cx));
                }
                ActivePopover::ProfileActions => {
                    root = root.child(self.view_profile_actions_popover(accent, cx));
                }
                ActivePopover::SaveMenu => {
                    root = root.child(self.view_save_menu_popover(accent, cx));
                }
                ActivePopover::BoxMode => {
                    root = root.child(self.view_box_mode_popover(accent, cx));
                }
                ActivePopover::MacroKind => {
                    root = root.child(self.view_macro_kind_popover(accent, cx));
                }
                ActivePopover::DefaultProfile => {
                    root = root.child(self.view_default_profile_popover(accent, cx));
                }
                ActivePopover::Language => {
                    root = root.child(self.view_language_popover(accent, cx));
                }
            }
        }

        if let Some(dlg) = self.confirm_dialog.clone() {
            root = root.child(self.view_confirm_modal(&dlg, accent, cx));
        }

        if let Some(diag) = self.diag_output.clone() {
            root = root.child(self.view_diag_modal(&diag, accent, cx));
        }

        if let Some((ref msg, is_err, _)) = self.toast {
            root = root.child(self.view_toast_overlay(msg.clone(), is_err, cx));
        }

        root
    }

    fn view_sidebar(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;

        let brand = div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(32.0))
                    .h(px(32.0))
                    .rounded(px(9.0))
                    .bg(with_alpha(accent, 0.14))
                    .border_1()
                    .border_color(with_alpha(accent, 0.30))
                    .child(icon(Icon::Keyboard, 15.0, accent)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(15.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary())
                            .child("OpenMAD"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(text_muted())
                            .child(format!("v{APP_VERSION}")),
                    ),
            )
            .child(
                div()
                    .id("lang-toggle")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(R_SM))
                    .bg(bg_elevated())
                    .border_1()
                    .border_color(border_subtle())
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_secondary())
                    .cursor_pointer()
                    .hover(|h| h.bg(bg_hover()).border_color(border_strong()).text_color(text_primary()))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_language(cx)))
                    .child(if l.is_pt() { "PT" } else { "EN" }),
            );

        let primary_items = [
            (NavSection::Keys, Icon::Keyboard, l.t("Teclas", "Keymap")),
            (NavSection::Lighting, Icon::Lightbulb, l.t("Iluminação", "Lighting")),
            (NavSection::Performance, Icon::Zap, l.t("Performance", "Performance")),
            (NavSection::Advanced, Icon::Layers, l.t("Avançado", "Advanced")),
            (NavSection::Macros, Icon::CircleDot, "Macros"),
            (NavSection::AppTrigger, Icon::AppWindow, l.t("Troca por App", "App Trigger")),
        ];

        let mut nav_primary = div().flex().flex_col().gap(px(3.0)).w_full();
        for (sec, ic, lbl) in primary_items {
            nav_primary = nav_primary.child(self.nav_item(sec, ic, lbl, accent, cx));
        }

        let sys_items = [
            (NavSection::System, Icon::HardDrive, l.t("Sistema & Flash", "System & Flash")),
            (NavSection::Settings, Icon::Settings, l.t("Configurações", "Settings")),
        ];
        let mut nav_sys = div().flex().flex_col().gap(px(3.0)).w_full();
        for (sec, ic, lbl) in sys_items {
            nav_sys = nav_sys.child(self.nav_item(sec, ic, lbl, accent, cx));
        }

        // Device status card at bottom of sidebar
        let status_color = if self.snap.connected {
            if self.snap.read_only {
                amber_warn()
            } else {
                green_ok()
            }
        } else if self.snap.in_bootloader {
            amber_warn()
        } else {
            red_danger()
        };

        let dev_title = if self.snap.connected {
            self.snap.board.name.clone()
        } else if self.snap.in_bootloader {
            l.t("Modo Bootloader", "Bootloader Mode").to_string()
        } else {
            l.t("Desconectado", "Disconnected").to_string()
        };

        let dev_sub = if self.snap.connected {
            let pv = self.snap.protocol_version.unwrap_or(0);
            if self.snap.read_only {
                format!("Protocolo v{pv} ({})", l.t("somente leitura", "read-only"))
            } else {
                format!("USB HID, proto v{pv}")
            }
        } else {
            l.t("Conecte via USB-C", "Connect via USB-C").to_string()
        };

        let device_card = well_box()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .p(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .child(
                        div()
                            .w(px(7.0))
                            .h(px(7.0))
                            .flex_shrink_0()
                            .rounded(px(999.0))
                            .bg(status_color),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .text_size(px(type_scale::CAPTION + 0.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary())
                                    .truncate()
                                    .child(dev_title),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(text_muted())
                                    .truncate()
                                    .child(dev_sub),
                            ),
                    ),
            )
            .child(
                secondary_button(
                    "hide-to-tray",
                    l.t("Minimizar p/ bandeja", "Minimize to tray"),
                    Some(Icon::Minimize),
                )
                .w_full()
                .h(px(28.0))
                .on_click(cx.listener(|this, _, _, cx| this.hide_to_tray(cx))),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w(px(236.0))
            .h_full()
            .flex_shrink_0()
            .p(px(16.0))
            .bg(bg_sidebar())
            .border_r_1()
            .border_color(border_subtle())
            .child(brand)
            .child(div().h(px(4.0)))
            .child(nav_primary)
            .child(div().w_full().h(px(1.0)).my(px(4.0)).bg(border_subtle()))
            .child(nav_sys)
            .child(div().flex_1())
            .child(device_card)
    }

    fn nav_item(
        &self,
        section: NavSection,
        ic: Icon,
        label: &'static str,
        accent: Hsla,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.section == section;
        let icon_color = if active { accent } else { text_secondary() };
        let label_color = if active { text_primary() } else { text_secondary() };

        div()
            .id(SharedString::from(format!("nav-{section:?}")))
            .flex()
            .items_center()
            .gap(px(10.0))
            .w_full()
            .px(px(10.0))
            .py(px(8.5))
            .rounded(px(R_MD))
            .bg(if active {
                with_alpha(accent, 0.14)
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
            .border_1()
            .border_color(if active {
                with_alpha(accent, 0.36)
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
            .cursor_pointer()
            .when(!active, |el| {
                el.hover(|h| h.bg(bg_well()).text_color(text_primary()))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.select_section(section, cx)))
            .child(
                div()
                    .w(px(3.0))
                    .h(px(16.0))
                    .rounded(px(999.0))
                    .bg(if active { accent } else { hsla(0.0, 0.0, 0.0, 0.0) }),
            )
            .child(icon(ic, 15.0, icon_color))
            .child(
                div()
                    .text_size(px(type_scale::BODY))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(label_color)
                    .child(label),
            )
    }

    fn view_header(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let title = self.section.title(l);
        let cur_prof = self
            .selected_profile
            .clone()
            .unwrap_or_else(|| l.t("(Sem perfil)", "(No profile)").to_string());

        let mut right_row = div().flex().items_center().gap(px(10.0));

        if self.has_unsaved_changes() {
            right_row = right_row.child(badge(
                l.t("Alterações em RAM", "Unsaved in RAM"),
                amber_warn(),
            ));
        }

        right_row = right_row.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(type_scale::CAPTION))
                        .text_color(text_muted())
                        .child(l.t("Perfil:", "Profile:")),
                )
                .child(
                    dropdown_trigger("header-profile-pick", cur_prof, 138.0).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.active_popover =
                                if this.active_popover == Some(ActivePopover::ProfileSelect) {
                                    None
                                } else {
                                    Some(ActivePopover::ProfileSelect)
                                };
                            cx.notify();
                        },
                    )),
                )
                .child(
                    icon_button("header-profile-more", Icon::MoreHorizontal, 15.0, text_primary(), false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active_popover =
                                if this.active_popover == Some(ActivePopover::ProfileActions) {
                                    None
                                } else {
                                    Some(ActivePopover::ProfileActions)
                                };
                            cx.notify();
                        })),
                ),
        );

        right_row = right_row.child(
            primary_button("header-save-btn", l.t("Salvar", "Save"), Some(Icon::Save), accent)
                .child(icon(Icon::ChevronDown, 12.0, contrast_on(accent)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.active_popover = if this.active_popover == Some(ActivePopover::SaveMenu) {
                        None
                    } else {
                        Some(ActivePopover::SaveMenu)
                    };
                    cx.notify();
                })),
        );

        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(58.0))
            .flex_shrink_0()
            .px(px(24.0))
            .bg(bg_header())
            .border_b_1()
            .border_color(border_subtle())
            .child(
                div()
                    .text_size(px(type_scale::TITLE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_primary())
                    .child(title),
            )
            .child(right_row)
    }

    fn view_body(&mut self, accent: Hsla, window: &mut Window, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let l = self.lang;
        let mut content = div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .w_full()
            .px(px(24.0))
            .py(px(18.0));

        if self.snap.connected && !self.snap.firmware_verified {
            let pv = self.snap.protocol_version.unwrap_or(0);
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .w_full()
                    .px(px(14.0))
                    .py(px(9.0))
                    .rounded(px(R_MD))
                    .bg(with_alpha(amber_warn(), 0.12))
                    .border_1()
                    .border_color(with_alpha(amber_warn(), 0.36))
                    .child(icon(Icon::AlertTriangle, 15.0, amber_warn()))
                    .child(
                        div()
                            .text_size(px(type_scale::CAPTION + 0.5))
                            .text_color(amber_warn())
                            .child(format!(
                                "{} v{pv} != v{KNOWN_PROTOCOL_VERSION}. {}",
                                l.t("Aviso: Protocolo do firmware", "Warning: Firmware protocol"),
                                l.t("Faça um backup antes de gravar.", "Take a backup before writing.")
                            )),
                    ),
            );
        }

        if self.snap.connected && self.snap.read_only {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .w_full()
                    .px(px(14.0))
                    .py(px(9.0))
                    .rounded(px(R_MD))
                    .bg(with_alpha(amber_warn(), 0.12))
                    .border_1()
                    .border_color(with_alpha(amber_warn(), 0.36))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(icon(Icon::AlertTriangle, 15.0, amber_warn()))
                            .child(
                                div()
                                    .text_size(px(type_scale::CAPTION + 0.5))
                                    .text_color(amber_warn())
                                    .child(
                                        self.snap
                                            .read_only_reason
                                            .clone()
                                            .unwrap_or_else(|| {
                                                l.t("Placa em modo somente leitura", "Board opened read-only")
                                                    .to_string()
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        secondary_button("unlock-banner-btn", l.t("Desbloquear Escrita", "Unlock Writes"), None)
                            .h(px(26.0))
                            .on_click(cx.listener(|this, _, _, cx| this.request_unlock_board(cx))),
                    ),
            );
        }

        if matches!(
            self.section,
            NavSection::Keys | NavSection::Lighting | NavSection::Performance | NavSection::Advanced
        ) {
            content = content.child(self.view_keyboard_card(accent, cx));
        }

        let page: AnyElement = match self.section {
            NavSection::Keys => self.view_keys_page(accent, cx).into_any_element(),
            NavSection::Lighting => self.view_lighting_page(accent, cx).into_any_element(),
            NavSection::Performance => self.view_performance_page(accent, cx).into_any_element(),
            NavSection::Advanced => self.view_advanced_page(accent, cx).into_any_element(),
            NavSection::Macros => self.view_macros_page(accent, window, cx).into_any_element(),
            NavSection::AppTrigger => self.view_app_trigger_page(accent, cx).into_any_element(),
            NavSection::System => self.view_system_page(accent, cx).into_any_element(),
            NavSection::Settings => self.view_settings_page(accent, cx).into_any_element(),
        };

        content = content.child(page);

        let centered_shell = div()
            .flex()
            .justify_center()
            .w_full()
            .child(content.max_w(px(1140.0)));

        div()
            .id("main-scroll-area")
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .overflow_y_scroll()
            .track_scroll(&self.page_scroll)
            .child(centered_shell)
    }

    fn view_keyboard_card(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;

        if !self.snap.connected && !self.demo_mode {
            let mut checklist = div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .mt(px(6.0))
                .p(px(14.0))
                .rounded(px(R_MD))
                .bg(bg_elevated())
                .border_1()
                .border_color(border_subtle())
                .child(
                    div()
                        .text_size(px(type_scale::CAPTION))
                        .text_color(text_secondary())
                        .child(l.t(
                            "1. Verifique se o cabo USB-C está conectado diretamente ao PC.",
                            "1. Ensure the USB-C cable is plugged directly into your PC.",
                        )),
                )
                .child(
                    div()
                        .text_size(px(type_scale::CAPTION))
                        .text_color(text_secondary())
                        .child(l.t(
                            "2. No Linux, garanta que a regra udev 60-openmad.rules está instalada.",
                            "2. On Linux, make sure the 60-openmad.rules udev rule is installed.",
                        )),
                )
                .child(
                    div()
                        .text_size(px(type_scale::CAPTION))
                        .text_color(text_secondary())
                        .child(l.t(
                            "3. O teclado não pode estar em modo bootloader / atualização de firmware.",
                            "3. Make sure the keyboard is not in bootloader / firmware update mode.",
                        )),
                );

            if let Some(ref e) = self.snap.error {
                checklist = checklist.child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(type_scale::CAPTION - 0.5))
                        .text_color(amber_warn())
                        .child(e.clone()),
                );
            }

            return empty_state(
                Icon::Usb,
                l.t("Nenhum teclado detectado", "No keyboard detected"),
                l.t(
                    "Aguardando dispositivo MAD68 HE / MAD60 HE (VID 0x373B)…",
                    "Waiting for MAD68 HE / MAD60 HE device (VID 0x373B)…",
                ),
                Some(checklist.into_any_element()),
                accent,
            );
        }

        let sel_hint = if self.adv_pick_target.is_some() && self.section == NavSection::Advanced {
            l.t(
                "Modo seleção de par: clique em uma tecla abaixo para atribuir",
                "Pair picking mode: click a key below to assign",
            )
            .to_string()
        } else if self.selected_keys.is_empty() {
            if self.section == NavSection::Keys {
                l.t(
                    "Clique em uma ou mais teclas abaixo para remapear",
                    "Click one or more keys below to remap",
                )
                .to_string()
            } else {
                l.t(
                    "0 teclas selecionadas (ajustes aplicam em todo o teclado)",
                    "0 keys selected (edits apply to the whole keyboard)",
                )
                .to_string()
            }
        } else {
            format!(
                "{} {}",
                self.selected_keys.len(),
                l.t("tecla(s) selecionada(s)", "key(s) selected")
            )
        };

        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .w_full()
            .child(
                div()
                    .text_size(px(type_scale::CAPTION + 0.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text_secondary())
                    .child(sel_hint),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(
                        compact_chip_button("zone-wasd", "WASD", false, accent).on_click(
                            cx.listener(|this, _, _, cx| this.select_key_zone(KeyZone::Wasd, cx)),
                        ),
                    )
                    .child(
                        compact_chip_button("zone-arrows", l.t("Setas", "Arrows"), false, accent)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.select_key_zone(KeyZone::Arrows, cx)
                            })),
                    )
                    .child(
                        compact_chip_button("zone-nums", l.t("Números", "Numbers"), false, accent)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.select_key_zone(KeyZone::Numbers, cx)
                            })),
                    )
                    .child(
                        compact_chip_button("zone-mods", "Mods", false, accent).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.select_key_zone(KeyZone::Modifiers, cx)
                            }),
                        ),
                    )
                    .child(
                        compact_chip_button("zone-all", l.t("Todas", "All"), false, accent)
                            .on_click(cx.listener(|this, _, _, cx| this.select_all_keys(cx))),
                    )
                    .child(
                        compact_chip_button("zone-clear", l.t("Limpar", "Clear"), false, accent)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.selected_keys.clear();
                                cx.notify();
                            })),
                    )
                    .child(
                        compact_chip_button("zone-inv", l.t("Inverter", "Invert"), false, accent)
                            .on_click(cx.listener(|this, _, _, cx| this.invert_keys(cx))),
                    )
                    .child(
                        icon_button(
                            "kb-collapse",
                            if self.keyboard_collapsed {
                                Icon::ChevronDown
                            } else {
                                Icon::ChevronUp
                            },
                            14.0,
                            text_secondary(),
                            true,
                        )
                        .w(px(26.0))
                        .h(px(26.0))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.keyboard_collapsed = !this.keyboard_collapsed;
                            cx.notify();
                        })),
                    ),
            );

        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .px(px(16.0))
            .py(px(14.0))
            .rounded(px(R_LG))
            .bg(bg_surface())
            .border_1()
            .border_color(border_card())
            .child(toolbar);

        if !self.keyboard_collapsed {
            let mode = match self.section {
                NavSection::Lighting => BoardViewMode::Lighting,
                NavSection::Performance => BoardViewMode::Performance,
                NavSection::Advanced => BoardViewMode::Advanced,
                _ => BoardViewMode::Keymap,
            };
            let cfg_ref = self.snap.config.as_ref();
            let adv_pair_highlight = if self.section == NavSection::Advanced
                && matches!(
                    self.adv_sub,
                    crate::app::AdvSubTab::RappySnappy | crate::app::AdvSubTab::Socd
                )
            {
                let k1 = (
                    self.adv_k1_r.parse::<usize>().unwrap_or(0),
                    self.adv_k1_c.parse::<usize>().unwrap_or(0),
                );
                let k2 = (
                    self.adv_k2_r.parse::<usize>().unwrap_or(0),
                    self.adv_k2_c.parse::<usize>().unwrap_or(0),
                );
                let slot_active = cfg_ref
                    .and_then(|c| c.advanced_keys.get(self.adv_slot))
                    .is_some_and(|ak| ak.is_active());
                if slot_active || self.adv_pick_target.is_some() || k1 != (0, 0) || k2 != (0, 0) {
                    Some((k1, k2))
                } else {
                    None
                }
            } else {
                None
            };
            let data = KeyboardRenderData {
                rows: self.snap.board.rows,
                cols: self.snap.board.cols,
                populated: self.snap.populated.clone(),
                selected: self.selected_keys.clone(),
                mode,
                layer: self.layer,
                keymap: cfg_ref.map(|c| c.keymap.clone()).unwrap_or_default(),
                actuation: cfg_ref.map(|c| c.actuation.clone()).unwrap_or_default(),
                rapid_trigger: cfg_ref.map(|c| c.rapid_trigger.clone()).unwrap_or_default(),
                trip_mm: self.snap.trip_mm.clone(),
                adc_raw: self.snap.adc_raw.clone(),
                calibration_view: self.section == NavSection::Performance
                    && self.perf_sub == PerfSubTab::Calibration,
                key_colors: cfg_ref.map(|c| c.key_colors.clone()).unwrap_or_default(),
                light_effect: self.light_draft.effect,
                light_color: [self.light_draft.r, self.light_draft.g, self.light_draft.b],
                advanced_keys: cfg_ref.map(|c| c.advanced_keys.clone()).unwrap_or_default(),
                adv_pair_highlight,
                accent,
            };
            let app_ent = cx.entity().clone();
            card = card.child(render_keyboard(data, self.hover_key.clone(), move |ev, _, cx| {
                app_ent.update(cx, |this, cx| this.on_keyboard_event(ev, cx));
            }));
        }

        card
    }

    // ---- Popovers ----

    fn popover_panel(&self, width: f32) -> gpui::Stateful<Div> {
        div()
            .id("popover-panel")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w(px(width))
            .p(px(8.0))
            .rounded(px(R_MD))
            .bg(bg_elevated())
            .border_1()
            .border_color(border_strong())
            .shadow(popover_shadow())
    }

    fn popover_option_row(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<String>,
        active: bool,
        accent: Hsla,
    ) -> gpui::Stateful<Div> {
        div()
            .id(id.into())
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(10.0))
            .py(px(7.0))
            .rounded(px(R_SM))
            .bg(if active {
                with_alpha(accent, 0.16)
            } else {
                hsla(0.0, 0.0, 0.0, 0.0)
            })
            .text_size(px(type_scale::CAPTION + 1.0))
            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
            .text_color(if active { accent } else { text_primary() })
            .cursor_pointer()
            .hover(|h| h.bg(bg_hover()))
            .active(|a| a.bg(bg_active()))
            .child(label.into())
            .when(active, |el| el.child(icon(Icon::Check, 13.0, accent)))
    }

    fn view_profile_select_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let mut list = div()
            .id("prof-select-scroll")
            .flex()
            .flex_col()
            .gap(px(3.0))
            .max_h(px(320.0))
            .overflow_y_scroll();
        if self.profiles.is_empty() {
            list = list.child(
                div()
                    .px(px(10.0))
                    .py(px(8.0))
                    .text_size(px(type_scale::CAPTION))
                    .text_color(text_muted())
                    .child(l.t("Nenhum perfil salvo", "No saved profiles")),
            );
        } else {
            for (idx, name) in self.profiles.iter().enumerate() {
                let active = self.selected_profile.as_deref() == Some(name.as_str());
                let n = name.clone();
                list = list.child(
                    self.popover_option_row(format!("prof-opt-{idx}"), name.clone(), active, accent)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_profile(n.clone(), cx);
                        })),
                );
            }
        }
        let panel = self.popover_panel(220.0).child(list);
        div()
            .absolute()
            .top(px(56.0))
            .right(px(154.0))
            .child(panel)
    }

    fn view_profile_actions_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let has_sel = self.selected_profile.is_some();

        let new_row = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .pb(px(4.0))
            .child(div().flex_1().child(self.input_new_profile.clone()))
            .child(
                primary_button("prof-create-btn", "", Some(Icon::Plus), accent)
                    .w(px(32.0))
                    .px(px(0.0))
                    .on_click(cx.listener(|this, _, _, cx| this.create_profile(false, cx))),
            );

        let mut panel = self.popover_panel(268.0).child(new_row);

        panel = panel.child(
            self.menu_action_row("prof-import", Icon::Upload, l.t("Importar JSON…", "Import JSON…"), false)
                .on_click(cx.listener(|this, _, _, cx| this.import_profile(cx))),
        );

        if has_sel {
            panel = panel
                .child(
                    self.menu_action_row("prof-export", Icon::Download, l.t("Exportar perfil", "Export profile"), false)
                        .on_click(cx.listener(|this, _, _, cx| this.export_profile(cx))),
                )
                .child(
                    self.menu_action_row("prof-dup", Icon::Copy, l.t("Duplicar perfil", "Duplicate profile"), false)
                        .on_click(cx.listener(|this, _, _, cx| this.duplicate_profile(cx))),
                )
                .child(
                    self.menu_action_row("prof-ren", Icon::Pencil, l.t("Renomear (usa campo acima)", "Rename (uses box above)"), false)
                        .on_click(cx.listener(|this, _, _, cx| this.rename_profile(cx))),
                )
                .child(
                    self.menu_action_row("prof-onboard", Icon::HardDrive, l.t("Definir como padrão Onboard", "Set as Onboard default"), false)
                        .on_click(cx.listener(|this, _, _, cx| this.request_save_profile_onboard(cx))),
                )
                .child(div().h(px(1.0)).w_full().my(px(2.0)).bg(border_subtle()))
                .child(
                    self.menu_action_row("prof-del", Icon::Trash, l.t("Excluir perfil", "Delete profile"), true)
                        .on_click(cx.listener(|this, _, _, cx| this.request_delete_profile(cx))),
                );
        }

        div()
            .absolute()
            .top(px(56.0))
            .right(px(120.0))
            .child(panel)
    }

    fn view_save_menu_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> Div {
        let l = self.lang;
        let prof_label = self
            .selected_profile
            .as_deref()
            .map(|n| format!("{} \"{n}\"", l.t("Salvar no perfil", "Save to profile")))
            .unwrap_or_else(|| l.t("Salvar no perfil", "Save to profile").to_string());

        let panel = self
            .popover_panel(286.0)
            .child(
                div()
                    .id("save-menu-profile")
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .w_full()
                    .px(px(10.0))
                    .py(px(9.0))
                    .rounded(px(R_SM))
                    .cursor_pointer()
                    .hover(|h| h.bg(bg_hover()))
                    .on_click(cx.listener(|this, _, _, cx| this.save_current_profile(cx)))
                    .child(icon(Icon::Save, 15.0, accent))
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
                                    .child(prof_label),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t("Salva em JSON no computador", "Saves JSON profile on disk")),
                            ),
                    ),
            )
            .child(
                div()
                    .id("save-menu-flash")
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .w_full()
                    .px(px(10.0))
                    .py(px(9.0))
                    .rounded(px(R_SM))
                    .cursor_pointer()
                    .hover(|h| h.bg(bg_hover()))
                    .on_click(cx.listener(|this, _, _, cx| this.request_commit_to_flash(cx)))
                    .child(icon(Icon::HardDrive, 15.0, green_ok()))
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
                                    .child(l.t("Gravar na Memória Flash", "Write to Keyboard Flash")),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(text_muted())
                                    .child(l.t(
                                        "Persiste no teclado ao desligar",
                                        "Persists on keyboard across reboots",
                                    )),
                            ),
                    ),
            );

        div()
            .absolute()
            .top(px(56.0))
            .right(px(24.0))
            .child(panel)
    }

    fn view_box_mode_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let l = self.lang;
        let modes = [
            (0u8, format!("0 · {}", l.t("Desligado", "Off"))),
            (1, format!("1 · {}", l.t("Cor Fixa", "Constant"))),
            (2, format!("2 · {}", l.t("Respiração", "Breathing"))),
            (3, format!("3 · {}", l.t("Onda RGB", "RGB Wave"))),
            (4, format!("4 · {}", l.t("Arco-Íris", "Rainbow"))),
            (5, format!("5 · {}", l.t("Espectro", "Spectrum"))),
            (6, format!("6 · {}", l.t("Flutuante", "Floating"))),
        ];
        let mut panel = self.popover_panel(220.0);
        for (id, label) in modes {
            let active = self.box_draft.mode == id;
            panel = panel.child(
                self.popover_option_row(format!("box-mode-{id}"), label, active, accent)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.box_draft.mode = id;
                        this.ram_dirty = true;
                        this.active_popover = None;
                        this.sampler
                            .send(openmad_core::sampler::DeviceCommand::SetBoxLight(this.box_draft));
                        cx.notify();
                    })),
            );
        }
        self.centered_picker_overlay(l.t("Modo da Faixa Lateral", "Side Strip Mode"), panel, cx)
    }

    fn view_macro_kind_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let l = self.lang;
        let kinds = ["tap", "down", "up", "delay", "text"];
        let mut panel = self.popover_panel(200.0);
        for k in kinds {
            let active = self.macro_step_kind == k;
            let k_str = k.to_string();
            panel = panel.child(
                self.popover_option_row(format!("macro-kind-{k}"), k, active, accent)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_macro_step_kind(k_str.clone(), cx);
                    })),
            );
        }
        self.centered_picker_overlay(l.t("Tipo de Passo da Macro", "Macro Step Type"), panel, cx)
    }

    fn view_default_profile_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let l = self.lang;
        let mut list = div()
            .id("def-prof-scroll")
            .flex()
            .flex_col()
            .gap(px(3.0))
            .max_h(px(320.0))
            .overflow_y_scroll()
            .child(
                self.popover_option_row(
                    "def-prof-none",
                    l.t("(Nenhum)", "(None)"),
                    self.switcher_cfg.default_profile.is_none(),
                    accent,
                )
                .on_click(cx.listener(|this, _, _, cx| this.set_default_profile(None, cx))),
            );
        for (idx, name) in self.profiles.iter().enumerate() {
            let active = self.switcher_cfg.default_profile.as_deref() == Some(name.as_str());
            let n = name.clone();
            list = list.child(
                self.popover_option_row(format!("def-prof-{idx}"), name.clone(), active, accent)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_default_profile(Some(n.clone()), cx);
                    })),
            );
        }
        let panel = self.popover_panel(240.0).child(list);
        self.centered_picker_overlay(l.t("Perfil Padrão de Fallback", "Default Fallback Profile"), panel, cx)
    }

    fn view_language_popover(&self, accent: Hsla, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let l = self.lang;
        let panel = self
            .popover_panel(220.0)
            .child(
                self.popover_option_row("lang-pt", "Português (BR)", l.is_pt(), accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_popover = None;
                        this.save_language(crate::i18n::Lang::Pt, cx);
                    })),
            )
            .child(
                self.popover_option_row("lang-en", "English", !l.is_pt(), accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_popover = None;
                        this.save_language(crate::i18n::Lang::En, cx);
                    })),
            );
        self.centered_picker_overlay(l.t("Idioma da Interface", "Interface Language"), panel, cx)
    }

    fn centered_picker_overlay(
        &self,
        title: &'static str,
        panel: gpui::Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        div()
            .id("centered-picker-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.active_popover = None;
                    cx.notify();
                }),
            )
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000066))
            .child(
                div()
                    .id("centered-picker-card")
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .p(px(12.0))
                    .rounded(px(R_LG))
                    .bg(bg_surface())
                    .border_1()
                    .border_color(border_strong())
                    .shadow(popover_shadow())
                    .child(
                        div()
                            .px(px(6.0))
                            .text_size(px(type_scale::CAPTION + 0.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_secondary())
                            .child(title),
                    )
                    .child(panel),
            )
    }

    fn menu_action_row(
        &self,
        id: impl Into<SharedString>,
        ic: Icon,
        label: &'static str,
        danger: bool,
    ) -> gpui::Stateful<Div> {
        let color = if danger { red_danger() } else { text_primary() };
        div()
            .id(id.into())
            .flex()
            .items_center()
            .gap(px(9.0))
            .w_full()
            .px(px(10.0))
            .py(px(7.5))
            .rounded(px(R_SM))
            .cursor_pointer()
            .text_size(px(type_scale::CAPTION + 0.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .hover(move |h| {
                h.bg(if danger {
                    with_alpha(red_danger(), 0.16)
                } else {
                    bg_hover()
                })
            })
            .child(icon(ic, 14.0, color))
            .child(label)
    }

    // ---- Modals & Toast ----

    fn view_confirm_modal(
        &self,
        dlg: &ConfirmDialog,
        accent: Hsla,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let l = self.lang;
        let confirm_btn = if dlg.danger {
            danger_button("confirm-ok", dlg.confirm_label.clone(), None)
                .on_click(cx.listener(|this, _, _, cx| this.accept_confirm_dialog(cx)))
        } else {
            primary_button("confirm-ok", dlg.confirm_label.clone(), None, accent)
                .on_click(cx.listener(|this, _, _, cx| this.accept_confirm_dialog(cx)))
        };

        div()
            .id("confirm-modal-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.confirm_dialog = None;
                    cx.notify();
                }),
            )
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000a6))
            .child(
                div()
                    .id("confirm-modal-card")
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .w(px(460.0))
                    .p(px(22.0))
                    .rounded(px(R_LG))
                    .bg(bg_surface())
                    .border_1()
                    .border_color(border_strong())
                    .shadow(popover_shadow())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(icon(
                                Icon::AlertTriangle,
                                18.0,
                                if dlg.danger { red_danger() } else { amber_warn() },
                            ))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary())
                                    .child(dlg.title.clone()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .text_color(text_secondary())
                            .child(dlg.body.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(10.0))
                            .mt(px(4.0))
                            .child(
                                secondary_button("confirm-cancel", l.t("Cancelar", "Cancel"), None)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_dialog = None;
                                        cx.notify();
                                    })),
                            )
                            .child(confirm_btn),
                    ),
            )
    }

    fn view_diag_modal(
        &self,
        diag: &DiagnosticOutput,
        accent: Hsla,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let l = self.lang;
        let wp = &diag.report.write_probe;
        let wp_badge = if !wp.ran {
            badge(l.t("Somente leitura", "Read-only"), text_secondary())
        } else if wp.match_ok == Some(true) && wp.restored != Some(false) {
            badge(l.t("Write Probe: PASSOU", "Write Probe: PASSED"), green_ok())
        } else {
            badge(l.t("Write Probe: FALHOU", "Write Probe: FAILED"), red_danger())
        };

        div()
            .id("diag-modal-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.diag_output = None;
                    cx.notify();
                }),
            )
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000a6))
            .child(
                div()
                    .id("diag-modal-card")
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .w(px(660.0))
                    .p(px(22.0))
                    .rounded(px(R_LG))
                    .bg(bg_surface())
                    .border_1()
                    .border_color(border_strong())
                    .shadow(popover_shadow())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(icon(Icon::HardDrive, 18.0, accent))
                                    .child(
                                        div()
                                            .text_size(px(16.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(text_primary())
                                            .child(l.t(
                                                "Relatório de Diagnóstico da Placa",
                                                "Board Diagnostic Report",
                                            )),
                                    ),
                            )
                            .child(wp_badge),
                    )
                    .child(
                        div()
                            .text_size(px(type_scale::CAPTION))
                            .text_color(text_muted())
                            .child(format!("{}: {}", l.t("Salvo em", "Saved to"), diag.path.display())),
                    )
                    .child(
                        div()
                            .id("diag-json-scroll")
                            .w_full()
                            .h(px(280.0))
                            .p(px(12.0))
                            .rounded(px(R_MD))
                            .bg(bg_base())
                            .border_1()
                            .border_color(border_subtle())
                            .overflow_y_scroll()
                            .track_scroll(&self.diag_scroll)
                            .text_size(px(11.0))
                            .text_color(text_secondary())
                            .child(diag.json.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(10.0))
                            .child(
                                secondary_button("diag-close", l.t("Fechar", "Close"), None)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.diag_output = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                secondary_button("diag-copy", l.t("Copiar JSON", "Copy JSON"), Some(Icon::Copy))
                                    .on_click(cx.listener(|this, _, _, cx| this.copy_diag_json(cx))),
                            )
                            .child(
                                primary_button(
                                    "diag-issue",
                                    l.t("Abrir Issue no GitHub", "Open GitHub Issue"),
                                    Some(Icon::ExternalLink),
                                    accent,
                                )
                                .on_click(cx.listener(|this, _, _, _| this.open_diag_issue_url())),
                            ),
                    ),
            )
    }

    fn view_toast_overlay(&self, msg: String, is_err: bool, cx: &mut Context<Self>) -> Div {
        let accent_c = if is_err { red_danger() } else { green_ok() };
        let ic = if is_err {
            Icon::AlertTriangle
        } else {
            Icon::Check
        };

        div()
            .absolute()
            .bottom(px(20.0))
            .right(px(24.0))
            .child(
                div()
                    .id("toast-card")
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(px(R_MD))
                    .bg(bg_elevated())
                    .border_1()
                    .border_color(with_alpha(accent_c, 0.72))
                    .shadow(popover_shadow())
                    .child(icon(ic, 15.0, accent_c))
                    .child(
                        div()
                            .text_size(px(type_scale::BODY))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(text_primary())
                            .child(msg),
                    )
                    .child(
                        icon_button("toast-close", Icon::X, 13.0, text_secondary(), true)
                            .w(px(24.0))
                            .h(px(24.0))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toast = None;
                                cx.notify();
                            })),
                    ),
            )
    }
}
