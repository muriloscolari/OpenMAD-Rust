//! Main OpenMAD-Rust GPUI application state, async polling, command dispatch, and keyboard recording.

use crate::i18n::Lang;
use crate::theme::dynamic_accent;
use crate::tray::{TrayAction, TrayHandle, TrayMenuState};
use crate::widgets::color_picker::{ColorDragState, hsv_to_rgb, rgb_to_hsv};
use crate::widgets::keyboard::{HoverKeyState, KeyboardEvent};
use crate::widgets::slider::ActiveSliderDrag;
use crate::widgets::text_input::{TextInput, TextInputEvent};
use gpui::{
    ClipboardItem, Context, Entity, FocusHandle, Focusable, Hsla, KeyDownEvent, KeyUpEvent, Render,
    ScrollHandle, Subscription, Window, prelude::*,
};
use openmad_core::device::FullConfig;
use openmad_core::diagnostics::DiagnosticOutput;
use openmad_core::features::{
    AdvancedKey, BoxLight, DeadBand, Dks, KeyboardFeature, LightInfo, MacroStep, TapDance,
    LIGHT_EFFECTS,
};
use openmad_core::keycodes;
use openmad_core::paths::{onboard_path, profile_dir, settings_path, switcher_config_path};
use openmad_core::profile::{
    key_str, list_profiles, profile_path, write_onboard_name, Profile, RapidTriggerSpec,
    TriggerBinding,
};
use openmad_core::protocol::{AdvancedKeyMode, FlashOp, BRIGHTNESS_MAX};
use openmad_core::sampler::{DeviceCommand, SamplerHandle, Snapshot};
use openmad_core::settings::{set_start_at_login, AppSettings};
use openmad_core::switcher::{
    list_windowed_processes, FallbackMode, Rule, SwitcherConfig, WindowedProcess,
};
use openmad_core::updater::{
    check_for_update, download_and_apply_update, UpdateInfo, REPO_SLUG,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const COLOR_PRESETS: &[(u8, u8, u8)] = &[
    (255, 255, 255),
    (255, 59, 48),
    (255, 149, 0),
    (255, 214, 10),
    (48, 209, 88),
    (100, 210, 255),
    (10, 132, 255),
    (191, 90, 242),
    (255, 55, 95),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Keys,
    Lighting,
    Performance,
    Advanced,
    Macros,
    AppTrigger,
    System,
    Settings,
}

impl NavSection {
    pub fn title(self, lang: Lang) -> &'static str {
        match self {
            Self::Keys => lang.t("Remapear Teclas", "Keymap"),
            Self::Lighting => lang.t("Iluminação", "Lighting"),
            Self::Performance => lang.t("Performance", "Performance"),
            Self::Advanced => lang.t("Teclas Avançadas", "Advanced Key"),
            Self::Macros => "Macros",
            Self::AppTrigger => lang.t("Troca por App", "App Trigger"),
            Self::System => lang.t("Sistema & Flash", "System & Flash"),
            Self::Settings => lang.t("Configurações", "Settings"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfSubTab {
    Travel,
    Calibration,
    Performance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPickerTab {
    Keyboard,
    System,
    Macro,
    Layer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvSubTab {
    RappySnappy,
    Socd,
    HoldClick,
    Dks,
    Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvPickTarget {
    Key1,
    Key2,
    MtTap,
    MtHold,
    Dks(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyZone {
    Wasd,
    Arrows,
    Numbers,
    Modifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePopover {
    ProfileSelect,
    ProfileActions,
    SaveMenu,
    BoxMode,
    MacroKind,
    DefaultProfile,
    Language,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    DeleteProfile(String),
    CommitToFlash,
    SaveProfileOnboard(String),
    StartCalibration,
    ResetKeymap,
    UnlockBoard(u16),
}

#[derive(Debug, Clone)]
pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

pub struct OpenMadApp {
    pub(crate) sampler: SamplerHandle,
    pub(crate) tray: Option<TrayHandle>,
    pub(crate) snap: Snapshot,
    pub(crate) root_focus: FocusHandle,
    pub(crate) page_scroll: ScrollHandle,
    pub(crate) diag_scroll: ScrollHandle,

    pub(crate) lang: Lang,
    pub(crate) section: NavSection,
    pub(crate) perf_sub: PerfSubTab,
    pub(crate) pick_tab: KeyPickerTab,
    pub(crate) adv_sub: AdvSubTab,
    pub(crate) layer: usize,
    pub(crate) selected_keys: BTreeSet<usize>,
    pub(crate) keyboard_collapsed: bool,
    pub(crate) active_popover: Option<ActivePopover>,
    pub(crate) lighting_advanced_rgb: bool,

    // Interactive widget shared pointer states
    pub(crate) active_slider: ActiveSliderDrag,
    pub(crate) color_drag: ColorDragState,
    pub(crate) hover_key: HoverKeyState,

    // Managed text inputs
    pub(crate) input_keycode_search: Entity<TextInput>,
    pub(crate) input_custom_hex: Entity<TextInput>,
    pub(crate) input_new_profile: Entity<TextInput>,
    pub(crate) input_light_hex: Entity<TextInput>,
    pub(crate) input_trigger_exe: Entity<TextInput>,
    pub(crate) input_trigger_title: Entity<TextInput>,
    pub(crate) input_debounce: Entity<TextInput>,
    pub(crate) input_dwell: Entity<TextInput>,
    pub(crate) input_macro_val: Entity<TextInput>,
    pub(crate) input_factory_confirm: Entity<TextInput>,
    _subscriptions: Vec<Subscription>,

    pub(crate) keycode_search: String,
    pub(crate) custom_hex_input: String,
    pub(crate) profiles: Vec<String>,
    pub(crate) selected_profile: Option<String>,
    pub(crate) new_profile_name: String,

    pub(crate) light_draft: LightInfo,
    pub(crate) light_hue: f32,
    pub(crate) light_sat: f32,
    pub(crate) light_val: f32,
    pub(crate) light_hex: String,
    pub(crate) box_draft: BoxLight,

    pub(crate) actuation_mm: f32,
    pub(crate) rt_enabled: bool,
    pub(crate) rt_press_mm: f32,
    pub(crate) rt_release_mm: f32,
    pub(crate) dead_top_mm: f32,
    pub(crate) dead_bot_mm: f32,

    pub(crate) adv_slot: usize,
    pub(crate) adv_mode: AdvancedKeyMode,
    pub(crate) adv_pick_target: Option<AdvPickTarget>,
    pub(crate) adv_k1_r: String,
    pub(crate) adv_k1_c: String,
    pub(crate) adv_k2_r: String,
    pub(crate) adv_k2_c: String,
    pub(crate) adv_apc: f32,
    pub(crate) adv_rt: bool,
    pub(crate) mt_tap: String,
    pub(crate) mt_hold: String,
    pub(crate) mt_timer: String,
    pub(crate) dks_draft: Dks,

    pub(crate) switcher_cfg: SwitcherConfig,
    pub(crate) trigger_exe: String,
    pub(crate) trigger_title: String,
    pub(crate) processes: Vec<WindowedProcess>,

    pub(crate) macro_slot: usize,
    pub(crate) macro_steps: Vec<MacroStep>,
    pub(crate) macro_step_kind: String,
    pub(crate) macro_step_val: String,
    pub(crate) macro_picker_open: bool,
    pub(crate) macro_recording: bool,
    pub(crate) macro_rec_last: Option<Instant>,

    pub(crate) factory_confirm: String,
    pub(crate) confirm_dialog: Option<ConfirmDialog>,
    pub(crate) diag_write_probe: bool,
    pub(crate) diag_running: bool,
    pub(crate) diag_output: Option<DiagnosticOutput>,

    pub(crate) settings: AppSettings,
    pub(crate) update_info: Option<Result<UpdateInfo, String>>,
    pub(crate) update_installing: bool,
    pub(crate) led_preview_restore: Option<LightInfo>,
    pub(crate) toast: Option<(String, bool, u8)>,
    pub(crate) last_config_seq: u64,
    pub(crate) ram_dirty: bool,
    pub(crate) last_window_title: String,
    pub(crate) demo_mode: bool,
}

impl Focusable for OpenMadApp {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.root_focus.clone()
    }
}

impl OpenMadApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sampler = SamplerHandle::start();
        let profiles = list_profiles(&profile_dir());
        let settings = AppSettings::load(&settings_path());
        let lang = Lang::from_code(&settings.language);
        let switcher_cfg = SwitcherConfig::load(&switcher_config_path());
        let selected_profile = std::env::var("OPENMAD_ACTIVE_PROFILE")
            .ok()
            .filter(|s| !s.is_empty() && profiles.contains(s))
            .or_else(|| profiles.first().cloned());

        let tray = TrayHandle::new(TrayMenuState {
            profiles: profiles.clone(),
            active_profile: selected_profile.clone(),
            switcher_enabled: switcher_cfg.enabled,
            is_pt: lang.is_pt(),
        });

        sampler.set_ui_open(true);
        sampler.set_telemetry_active(true);
        let snap = sampler.read_snapshot();

        let demo_mode = std::env::args().any(|a| a.starts_with("--screenshot="))
            || std::env::args().any(|a| a == "--demo");
        let initial_section = std::env::args()
            .find_map(|a| {
                a.strip_prefix("--screenshot=")
                    .or_else(|| a.strip_prefix("--section="))
                    .map(str::to_string)
            })
            .map(|s| match s.as_str() {
                "lighting" => NavSection::Lighting,
                "performance" => NavSection::Performance,
                "advanced" => NavSection::Advanced,
                "macros" => NavSection::Macros,
                "app-trigger" => NavSection::AppTrigger,
                "remap" | "keys" => NavSection::Keys,
                "system" => NavSection::System,
                "settings" => NavSection::Settings,
                _ => NavSection::Performance,
            })
            .unwrap_or(NavSection::Performance);

        let light_draft = LightInfo {
            effect: 13,
            speed: 128,
            r: 10,
            g: 132,
            b: 255,
            brightness: 160,
        };
        let accent = dynamic_accent([light_draft.r, light_draft.g, light_draft.b]);

        // Create managed TextInput entities
        let input_keycode_search = cx.new(|cx| {
            TextInput::new(
                cx,
                lang.t(
                    "Buscar tecla (ex: Enter, KP7, Vol, F12)…",
                    "Search keycode (e.g. Enter, KP7, Vol, F12)…",
                ),
                "",
                accent,
            )
        });
        let input_custom_hex = cx.new(|cx| TextInput::new(cx, "0x0004", "", accent));
        let input_new_profile = cx.new(|cx| {
            TextInput::new(cx, lang.t("Novo perfil…", "New profile…"), "", accent)
        });
        let input_light_hex = cx.new(|cx| TextInput::new(cx, "#0A84FF", "#0A84FF", accent));
        let input_trigger_exe = cx.new(|cx| {
            TextInput::new(
                cx,
                lang.t("Executável (ex: cs2, firefox)", "Executable (e.g. cs2, firefox)"),
                "",
                accent,
            )
        });
        let input_trigger_title = cx.new(|cx| {
            TextInput::new(
                cx,
                lang.t("Título da janela (opcional, *)", "Window title (optional, *)"),
                "",
                accent,
            )
        });
        let input_debounce = cx.new(|cx| {
            TextInput::new(cx, "400", switcher_cfg.debounce_ms.to_string(), accent)
        });
        let input_dwell = cx.new(|cx| {
            TextInput::new(cx, "800", switcher_cfg.min_dwell_ms.to_string(), accent)
        });
        let input_macro_val = cx.new(|cx| {
            TextInput::new(
                cx,
                lang.t("Keycode (0x04) / ms / texto", "Keycode (0x04) / ms / text"),
                "0x0004",
                accent,
            )
        });
        let input_factory_confirm = cx.new(|cx| {
            TextInput::new(
                cx,
                lang.t("Digite RESET", "Type RESET"),
                "",
                crate::theme::red_danger(),
            )
        });

        let mut subs = Vec::new();
        subs.push(cx.subscribe(&input_keycode_search, |this, _, ev, cx| {
            if let TextInputEvent::Changed(s) = ev {
                this.keycode_search = s.clone();
                cx.notify();
            }
        }));
        subs.push(cx.subscribe(&input_custom_hex, |this, _, ev, cx| match ev {
            TextInputEvent::Changed(s) => {
                this.custom_hex_input = s.clone();
                cx.notify();
            }
            TextInputEvent::Submitted => {
                this.assign_custom_hex_keycode(cx);
            }
        }));
        subs.push(cx.subscribe(&input_new_profile, |this, _, ev, cx| match ev {
            TextInputEvent::Changed(s) => {
                this.new_profile_name = s.clone();
                cx.notify();
            }
            TextInputEvent::Submitted => {
                this.create_profile(false, cx);
            }
        }));
        subs.push(cx.subscribe(&input_light_hex, |this, _, ev, cx| {
            if let TextInputEvent::Changed(s) = ev {
                this.on_light_hex_changed(s.clone(), cx);
            }
        }));
        subs.push(cx.subscribe(&input_trigger_exe, |this, _, ev, cx| match ev {
            TextInputEvent::Changed(s) => {
                this.trigger_exe = s.clone();
                cx.notify();
            }
            TextInputEvent::Submitted => {
                this.add_trigger_rule(cx);
            }
        }));
        subs.push(cx.subscribe(&input_trigger_title, |this, _, ev, cx| match ev {
            TextInputEvent::Changed(s) => {
                this.trigger_title = s.clone();
                cx.notify();
            }
            TextInputEvent::Submitted => {
                this.add_trigger_rule(cx);
            }
        }));
        subs.push(cx.subscribe(&input_debounce, |this, _, ev, cx| {
            if let TextInputEvent::Changed(s) = ev {
                if let Ok(v) = s.trim().parse::<u64>() {
                    this.switcher_cfg.debounce_ms = v.min(5000);
                    let _ = this.switcher_cfg.save(&switcher_config_path());
                    this.sampler.send(DeviceCommand::ReloadSwitcher);
                    cx.notify();
                }
            }
        }));
        subs.push(cx.subscribe(&input_dwell, |this, _, ev, cx| {
            if let TextInputEvent::Changed(s) = ev {
                if let Ok(v) = s.trim().parse::<u64>() {
                    this.switcher_cfg.min_dwell_ms = v.min(10000);
                    let _ = this.switcher_cfg.save(&switcher_config_path());
                    this.sampler.send(DeviceCommand::ReloadSwitcher);
                    cx.notify();
                }
            }
        }));
        subs.push(cx.subscribe(&input_macro_val, |this, _, ev, cx| match ev {
            TextInputEvent::Changed(s) => {
                this.macro_step_val = s.clone();
                cx.notify();
            }
            TextInputEvent::Submitted => {
                this.add_macro_step(cx);
            }
        }));
        subs.push(cx.subscribe(&input_factory_confirm, |this, _, ev, cx| {
            if let TextInputEvent::Changed(s) = ev {
                this.factory_confirm = s.clone();
                cx.notify();
            }
        }));

        // Intercept window close button for close-to-tray behavior
        let entity_for_close = cx.entity().clone();
        window.on_window_should_close(cx, move |window, cx| {
            entity_for_close.update(cx, |this, cx| this.handle_window_close(window, cx))
        });

        // Background update check on startup
        if settings.check_updates && !demo_mode {
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async { check_for_update() })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.on_update_checked(res, cx);
                });
            })
            .detach();
        }

        // Periodic polling loop for sampler snapshot, toast TTL, and tray events
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let tick_ms = this
                    .read_with(cx, |app, _| app.desired_tick_ms())
                    .unwrap_or(180);
                cx.background_executor()
                    .timer(Duration::from_millis(tick_ms))
                    .await;
                let keep_going = this
                    .update_in(cx, |app, window, cx| {
                        app.on_tick(window, cx);
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        let mut app = Self {
            sampler,
            tray,
            snap,
            root_focus: cx.focus_handle(),
            page_scroll: ScrollHandle::new(),
            diag_scroll: ScrollHandle::new(),
            lang,
            section: initial_section,
            perf_sub: PerfSubTab::Travel,
            pick_tab: KeyPickerTab::Keyboard,
            adv_sub: AdvSubTab::RappySnappy,
            layer: 0,
            selected_keys: BTreeSet::new(),
            keyboard_collapsed: false,
            active_popover: None,
            lighting_advanced_rgb: false,
            active_slider: Rc::new(RefCell::new(None)),
            color_drag: Rc::new(Cell::new(None)),
            hover_key: Rc::new(Cell::new(None)),
            input_keycode_search,
            input_custom_hex,
            input_new_profile,
            input_light_hex,
            input_trigger_exe,
            input_trigger_title,
            input_debounce,
            input_dwell,
            input_macro_val,
            input_factory_confirm,
            _subscriptions: subs,
            keycode_search: String::new(),
            custom_hex_input: String::new(),
            profiles,
            selected_profile,
            new_profile_name: String::new(),
            light_draft,
            light_hue: 211.0,
            light_sat: 0.96,
            light_val: 1.0,
            light_hex: "#0A84FF".into(),
            box_draft: BoxLight::default(),
            actuation_mm: 2.0,
            rt_enabled: false,
            rt_press_mm: 0.30,
            rt_release_mm: 0.30,
            dead_top_mm: 0.10,
            dead_bot_mm: 0.10,
            adv_slot: 0,
            adv_mode: AdvancedKeyMode::Socd,
            adv_pick_target: None,
            adv_k1_r: "2".into(),
            adv_k1_c: "1".into(),
            adv_k2_r: "2".into(),
            adv_k2_c: "3".into(),
            adv_apc: 0.30,
            adv_rt: true,
            mt_tap: "0x0004".into(),
            mt_hold: "0x00E1".into(),
            mt_timer: "200".into(),
            dks_draft: Dks::empty(0),
            switcher_cfg,
            trigger_exe: String::new(),
            trigger_title: String::new(),
            processes: Vec::new(),
            macro_slot: 0,
            macro_steps: Vec::new(),
            macro_step_kind: "tap".into(),
            macro_step_val: "0x0004".into(),
            macro_picker_open: false,
            macro_recording: false,
            macro_rec_last: None,
            factory_confirm: String::new(),
            confirm_dialog: None,
            diag_write_probe: true,
            diag_running: false,
            diag_output: None,
            settings,
            update_info: None,
            update_installing: false,
            led_preview_restore: None,
            toast: None,
            last_config_seq: 0,
            ram_dirty: false,
            last_window_title: "OpenMAD-Rust".to_string(),
            demo_mode,
        };
        app.sync_focus_polling();
        if initial_section == NavSection::AppTrigger {
            app.refresh_processes(cx);
        }
        app
    }

    fn desired_tick_ms(&self) -> u64 {
        let fast = self.section == NavSection::Performance
            || self.toast.is_some()
            || self.macro_recording
            || self.diag_running;
        if fast { 33 } else { 100 }
    }

    pub fn accent(&self) -> Hsla {
        dynamic_accent([self.light_draft.r, self.light_draft.g, self.light_draft.b])
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.ram_dirty
    }

    fn sync_input_accents(&self, cx: &mut Context<Self>) {
        let accent = self.accent();
        for inp in [
            &self.input_keycode_search,
            &self.input_custom_hex,
            &self.input_new_profile,
            &self.input_light_hex,
            &self.input_trigger_exe,
            &self.input_trigger_title,
            &self.input_debounce,
            &self.input_dwell,
            &self.input_macro_val,
        ] {
            inp.update(cx, |i, cx| i.set_accent(accent, cx));
        }
    }

    fn sync_input_placeholders(&self, cx: &mut Context<Self>) {
        let l = self.lang;
        self.input_keycode_search.update(cx, |i, cx| {
            i.set_placeholder(
                l.t(
                    "Buscar tecla (ex: Enter, KP7, Vol, F12)…",
                    "Search keycode (e.g. Enter, KP7, Vol, F12)…",
                ),
                cx,
            )
        });
        self.input_new_profile
            .update(cx, |i, cx| i.set_placeholder(l.t("Novo perfil…", "New profile…"), cx));
        self.input_trigger_exe.update(cx, |i, cx| {
            i.set_placeholder(
                l.t("Executável (ex: cs2, firefox)", "Executable (e.g. cs2, firefox)"),
                cx,
            )
        });
        self.input_trigger_title.update(cx, |i, cx| {
            i.set_placeholder(
                l.t("Título da janela (opcional, *)", "Window title (optional, *)"),
                cx,
            )
        });
        self.input_macro_val.update(cx, |i, cx| {
            i.set_placeholder(
                l.t("Keycode (0x04) / ms / texto", "Keycode (0x04) / ms / text"),
                cx,
            )
        });
        self.input_factory_confirm
            .update(cx, |i, cx| i.set_placeholder(l.t("Digite RESET", "Type RESET"), cx));
    }

    pub fn handle_window_close(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.settings.close_to_tray && self.tray.is_some() && !self.demo_mode {
            self.hide_to_tray(cx);
            false
        } else {
            self.tray.take();
            self.sampler.stop_and_join();
            cx.quit();
            true
        }
    }

    pub fn hide_to_tray(&mut self, cx: &mut Context<Self>) {
        self.sampler.set_ui_open(false);
        self.sampler.set_telemetry_active(false);
        self.sampler.set_fg_watch_ui(false);
        if self.tray.is_some() && !self.demo_mode {
            crate::request_relaunch_minimized(self.selected_profile.as_deref());
            self.tray.take();
            self.sampler.stop_and_join();
            cx.quit();
        }
    }

    fn on_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut changed = false;
        let next_snap = self.sampler.read_snapshot();
        if self.section == NavSection::Performance
            || next_snap.connected != self.snap.connected
            || next_snap.in_bootloader != self.snap.in_bootloader
            || next_snap.config_seq != self.snap.config_seq
            || next_snap.foreground_exe != self.snap.foreground_exe
            || next_snap.read_only != self.snap.read_only
            || next_snap.firmware_verified != self.snap.firmware_verified
            || next_snap.active_profile != self.snap.active_profile
            || next_snap.error != self.snap.error
            || next_snap.hid_interfaces.len() != self.snap.hid_interfaces.len()
        {
            changed = true;
        }
        self.snap = next_snap;

        let desired_title = if self.snap.connected {
            format!("OpenMAD-Rust — {}", self.snap.board.name)
        } else {
            "OpenMAD-Rust".to_string()
        };
        if desired_title != self.last_window_title {
            window.set_window_title(&desired_title);
            self.last_window_title = desired_title;
        }

        let is_dragging =
            self.color_drag.get().is_some() || self.active_slider.borrow().is_some();
        if self.snap.config_seq != self.last_config_seq && !is_dragging {
            if let Some(ref active) = self.snap.active_profile {
                if self.selected_profile.as_deref() != Some(active.as_str()) {
                    self.selected_profile = Some(active.clone());
                    self.sync_tray_state();
                }
            }
            if let Some(cfg) = self.snap.config.clone() {
                self.sync_drafts_from_config(&cfg, cx);
            }
            self.last_config_seq = self.snap.config_seq;
            self.ram_dirty = false;
            changed = true;
        }

        if let Some((m, err)) = self.sampler.take_toast() {
            self.show_toast(m, err);
            changed = true;
        }

        if let Some((_, _, ref mut ttl)) = self.toast {
            if *ttl == 0 {
                self.toast = None;
                changed = true;
            } else {
                *ttl -= 1;
            }
        }

        if let Some(ref tray) = self.tray {
            if let Some(action) = tray.poll_event() {
                changed = true;
                match action {
                    TrayAction::ShowWindow => {
                        window.activate_window();
                        cx.activate(true);
                    }
                    TrayAction::HideWindow => {
                        self.hide_to_tray(cx);
                        return;
                    }
                    TrayAction::ToggleSwitcher => {
                        self.switcher_cfg.enabled = !self.switcher_cfg.enabled;
                        let _ = self.switcher_cfg.save(&switcher_config_path());
                        self.sampler.send(DeviceCommand::ReloadSwitcher);
                        self.sync_tray_state();
                        self.show_toast(
                            if self.switcher_cfg.enabled {
                                self.lang
                                    .t("Troca automática ativada", "Auto-switcher enabled")
                            } else {
                                self.lang
                                    .t("Troca automática desativada", "Auto-switcher paused")
                            },
                            false,
                        );
                    }
                    TrayAction::CommitToFlash => {
                        self.sampler.send(DeviceCommand::CommitToFlash);
                        self.ram_dirty = false;
                    }
                    TrayAction::ApplyProfile(name) => {
                        self.selected_profile = Some(name.clone());
                        self.sync_tray_state();
                        self.sampler.send(DeviceCommand::ApplyProfile {
                            name,
                            flash_op: FlashOp::Normal,
                        });
                    }
                    TrayAction::Quit => {
                        self.tray.take();
                        self.sampler.stop_and_join();
                        cx.quit();
                        return;
                    }
                }
            }
        }

        if changed {
            cx.notify();
        }
    }

    pub fn sync_tray_state(&self) {
        if let Some(ref tray) = self.tray {
            tray.update_state(TrayMenuState {
                profiles: self.profiles.clone(),
                active_profile: self.selected_profile.clone(),
                switcher_enabled: self.switcher_cfg.enabled,
                is_pt: self.lang.is_pt(),
            });
        }
    }

    pub fn sync_focus_polling(&self) {
        self.sampler.set_ui_open(true);
        self.sampler
            .set_telemetry_active(self.section == NavSection::Performance);
        self.sampler
            .set_fg_watch_ui(self.section == NavSection::AppTrigger);

        if self.section == NavSection::Performance && self.perf_sub == PerfSubTab::Travel {
            let cols = self.snap.board.cols.max(1);
            let idx = self
                .selected_keys
                .iter()
                .next()
                .copied()
                .unwrap_or_else(|| {
                    (2 * cols + 1).min(self.snap.board.total_keys().saturating_sub(1))
                });
            self.sampler
                .send(DeviceCommand::SetFocusKey(Some((idx / cols, idx % cols))));
        } else {
            self.sampler.send(DeviceCommand::SetFocusKey(None));
        }
        let poll_adc =
            self.section == NavSection::Performance && self.perf_sub == PerfSubTab::Calibration;
        self.sampler.send(DeviceCommand::SetPollAdc(poll_adc));
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, is_err: bool) {
        self.toast = Some((msg.into(), is_err, 110));
    }

    pub fn target_indices(&self) -> Vec<usize> {
        if self.selected_keys.is_empty() {
            self.snap
                .populated
                .iter()
                .enumerate()
                .filter(|(_, &p)| p)
                .map(|(i, _)| i)
                .collect()
        } else {
            self.selected_keys.iter().copied().collect()
        }
    }

    fn sync_adv_slot_from_config(&mut self, cfg: &FullConfig) {
        if let Some(ak) = cfg.advanced_keys.get(self.adv_slot) {
            self.adv_k1_r = ak.key1_row.to_string();
            self.adv_k1_c = ak.key1_col.to_string();
            self.adv_k2_r = ak.key2_row.to_string();
            self.adv_k2_c = ak.key2_col.to_string();
            if ak.rs_apc_lv > 0 {
                self.adv_apc = (ak.rs_apc_lv as f32) * 0.01;
            }
            self.adv_rt = ak.rt_sw != 0;
            if matches!(
                ak.mode,
                AdvancedKeyMode::Socd
                    | AdvancedKeyMode::SocdKey1
                    | AdvancedKeyMode::SocdKey2
                    | AdvancedKeyMode::SocdBalance
            ) {
                self.adv_mode = ak.mode;
            }
        }
        if let Some(td) = cfg.tap_dance.get(self.adv_slot) {
            self.mt_tap = format!("{:#06x}", td.tap);
            self.mt_hold = format!("{:#06x}", td.hold);
            self.mt_timer = td.timer_ms.to_string();
        }
        if let Some(dks) = cfg.dks.get(self.adv_slot) {
            self.dks_draft = dks.clone();
        }
    }

    fn sync_drafts_from_config(&mut self, cfg: &FullConfig, cx: &mut Context<Self>) {
        self.light_draft = cfg.light;
        if self.light_draft.speed == 0 {
            self.light_draft.speed = 128;
        }
        let (h, s, v) = rgb_to_hsv(self.light_draft.r, self.light_draft.g, self.light_draft.b);
        self.light_hue = h;
        self.light_sat = s;
        self.light_val = v;
        self.light_hex = format!(
            "#{:02X}{:02X}{:02X}",
            self.light_draft.r, self.light_draft.g, self.light_draft.b
        );
        self.input_light_hex
            .update(cx, |i, cx| i.set_value(self.light_hex.clone(), cx));
        self.sync_input_accents(cx);

        self.box_draft = cfg.box_light;
        self.dead_top_mm = cfg.dead_band.top_mm;
        self.dead_bot_mm = cfg.dead_band.bottom_mm;
        let idx = self.selected_keys.iter().next().copied().unwrap_or(0);
        if let Some(&act) = cfg.actuation.get(idx).or_else(|| cfg.actuation.first()) {
            self.actuation_mm = act;
        }
        if let Some(rt) = cfg
            .rapid_trigger
            .get(idx)
            .or_else(|| cfg.rapid_trigger.first())
        {
            self.rt_enabled = rt.enabled;
            self.rt_press_mm = rt.press_mm;
            self.rt_release_mm = rt.release_mm;
        }
        if let Some(m) = cfg.macros.get(self.macro_slot) {
            self.macro_steps = m.clone();
        }
        self.sync_adv_slot_from_config(cfg);
    }

    // ---- Navigation & Language ----

    pub fn select_section(&mut self, sec: NavSection, cx: &mut Context<Self>) {
        if self.section != sec {
            self.macro_recording = false;
            self.adv_pick_target = None;
            self.page_scroll
                .set_offset(gpui::point(gpui::px(0.0), gpui::px(0.0)));
        }
        self.section = sec;
        self.active_popover = None;
        self.sync_focus_polling();
        if sec == NavSection::AppTrigger && self.processes.is_empty() {
            self.refresh_processes(cx);
        }
        cx.notify();
    }

    pub fn toggle_language(&mut self, cx: &mut Context<Self>) {
        let next = if self.lang.is_pt() { Lang::En } else { Lang::Pt };
        self.save_language(next, cx);
    }

    pub fn save_language(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        self.settings.language = lang.code().to_string();
        let _ = self.settings.save(&settings_path());
        self.sync_tray_state();
        self.sync_input_placeholders(cx);
        cx.notify();
    }

    // ---- Keyboard selection ----

    pub fn on_keyboard_event(&mut self, ev: KeyboardEvent, cx: &mut Context<Self>) {
        let cols = self.snap.board.cols.max(1);
        let r = ev.index / cols;
        let c = ev.index % cols;
        if self.section == NavSection::Advanced {
            match self.adv_pick_target {
                Some(AdvPickTarget::Key1) => {
                    self.adv_k1_r = r.to_string();
                    self.adv_k1_c = c.to_string();
                    self.adv_pick_target = None;
                    cx.notify();
                    return;
                }
                Some(AdvPickTarget::Key2) => {
                    self.adv_k2_r = r.to_string();
                    self.adv_k2_c = c.to_string();
                    self.adv_pick_target = None;
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }
        if ev.toggle {
            if !self.selected_keys.remove(&ev.index) {
                self.selected_keys.insert(ev.index);
            }
        } else {
            self.selected_keys.clear();
            self.selected_keys.insert(ev.index);
        }
        if let Some(ref cfg) = self.snap.config {
            if let Some(&act) = cfg.actuation.get(ev.index) {
                self.actuation_mm = act;
            }
            if let Some(rt) = cfg.rapid_trigger.get(ev.index) {
                self.rt_enabled = rt.enabled;
                self.rt_press_mm = rt.press_mm;
                self.rt_release_mm = rt.release_mm;
            }
        }
        self.sync_focus_polling();
        cx.notify();
    }

    pub fn select_key_zone(&mut self, zone: KeyZone, cx: &mut Context<Self>) {
        self.selected_keys = self.zone_indices(zone);
        self.sync_focus_polling();
        cx.notify();
    }

    pub fn select_all_keys(&mut self, cx: &mut Context<Self>) {
        self.selected_keys = self
            .snap
            .populated
            .iter()
            .enumerate()
            .filter(|(_, &p)| p)
            .map(|(i, _)| i)
            .collect();
        cx.notify();
    }

    pub fn invert_keys(&mut self, cx: &mut Context<Self>) {
        let mut next = BTreeSet::new();
        for (i, &p) in self.snap.populated.iter().enumerate() {
            if p && !self.selected_keys.contains(&i) {
                next.insert(i);
            }
        }
        self.selected_keys = next;
        cx.notify();
    }

    fn zone_indices(&self, zone: KeyZone) -> BTreeSet<usize> {
        let cols = self.snap.board.cols.max(1);
        let rows = self.snap.board.rows;
        if let Some(ref cfg) = self.snap.config {
            let dec = keycodes::decode_keymap(&cfg.keymap, 0, rows, cols);
            let mut out = BTreeSet::new();
            for (r, row) in dec.iter().enumerate() {
                for (c, &kc) in row.iter().enumerate() {
                    let idx = r * cols + c;
                    if !self.snap.populated.get(idx).copied().unwrap_or(true) {
                        continue;
                    }
                    let matched = match zone {
                        KeyZone::Wasd => matches!(kc, 0x001A | 0x0004 | 0x0016 | 0x0007),
                        KeyZone::Arrows => matches!(kc, 0x004F..=0x0052),
                        KeyZone::Numbers => matches!(kc, 0x001E..=0x0027),
                        KeyZone::Modifiers => matches!(kc, 0x00E0..=0x00E7),
                    };
                    if matched {
                        out.insert(idx);
                    }
                }
            }
            if !out.is_empty() {
                return out;
            }
        }
        let mut out = BTreeSet::new();
        match zone {
            KeyZone::Wasd => {
                for (r, c) in [(1, 2), (2, 1), (2, 2), (2, 3)] {
                    let idx = r * cols + c;
                    if idx < self.snap.populated.len() && self.snap.populated[idx] {
                        out.insert(idx);
                    }
                }
            }
            KeyZone::Numbers => {
                for c in 1..=10 {
                    let idx = c;
                    if idx < self.snap.populated.len() && self.snap.populated[idx] {
                        out.insert(idx);
                    }
                }
            }
            KeyZone::Arrows | KeyZone::Modifiers => {}
        }
        out
    }

    // ---- Profiles ----

    fn snapshot_into_profile(&self, prof: &mut Profile) {
        prof.light = Some(self.light_draft);
        prof.box_light = Some(self.box_draft);
        prof.dead_band = Some(DeadBand {
            top_mm: self.dead_top_mm,
            bottom_mm: self.dead_bot_mm,
        });

        if let Some(ref cfg) = self.snap.config {
            prof.feature = Some(cfg.feature);
            prof.game_mode = Some(cfg.game_mode);
            prof.bottom_optimize = Some(cfg.bottom_optimize);
            prof.key_colors = Some(cfg.key_colors.clone());
            prof.dks = Some(cfg.dks.clone());
            prof.tap_dance = Some(cfg.tap_dance.clone());
            prof.advanced_keys = Some(cfg.advanced_keys.clone());

            let cols = self.snap.board.cols.max(1);
            if let Some(&def_act) = cfg.actuation.first() {
                prof.actuation_default = Some(def_act);
                prof.actuation_overrides.clear();
                for (i, &val) in cfg.actuation.iter().enumerate() {
                    if (val - def_act).abs() > 0.005 {
                        prof.actuation_overrides
                            .insert(key_str(i / cols, i % cols), val);
                    }
                }
            }
            if let Some(def_rt) = cfg.rapid_trigger.first() {
                let def_spec = RapidTriggerSpec::from(def_rt);
                prof.rapid_trigger_default = Some(def_spec);
                prof.rapid_trigger_overrides.clear();
                for (i, rt) in cfg.rapid_trigger.iter().enumerate() {
                    if rt.enabled != def_spec.enabled
                        || (rt.press_mm - def_spec.press_mm).abs() > 0.005
                        || (rt.release_mm - def_spec.release_mm).abs() > 0.005
                    {
                        prof.rapid_trigger_overrides.insert(
                            key_str(i / cols, i % cols),
                            RapidTriggerSpec::from(rt),
                        );
                    }
                }
            }
        } else {
            prof.actuation_default = Some(self.actuation_mm);
            prof.rapid_trigger_default = Some(RapidTriggerSpec {
                enabled: self.rt_enabled,
                press_mm: self.rt_press_mm,
                release_mm: self.rt_release_mm,
            });
        }
    }

    pub fn select_profile(&mut self, name: String, cx: &mut Context<Self>) {
        self.active_popover = None;
        self.selected_profile = Some(name.clone());
        self.sync_tray_state();
        if !self.snap.connected {
            if let Ok(path) = profile_path(&profile_dir(), &name) {
                if let Ok(prof) = Profile::load(&path) {
                    if let Some(light) = prof.light {
                        self.light_draft = light;
                        let (h, s, v) = rgb_to_hsv(light.r, light.g, light.b);
                        self.light_hue = h;
                        self.light_sat = s;
                        self.light_val = v;
                        self.light_hex = format!("#{:02X}{:02X}{:02X}", light.r, light.g, light.b);
                        self.input_light_hex
                            .update(cx, |i, cx| i.set_value(self.light_hex.clone(), cx));
                        self.sync_input_accents(cx);
                    }
                    if let Some(bl) = prof.box_light {
                        self.box_draft = bl;
                    }
                    if let Some(db) = prof.dead_band {
                        self.dead_top_mm = db.top_mm;
                        self.dead_bot_mm = db.bottom_mm;
                    }
                    if let Some(act) = prof.actuation_default {
                        self.actuation_mm = act;
                    }
                    if let Some(rt) = prof.rapid_trigger_default {
                        self.rt_enabled = rt.enabled;
                        self.rt_press_mm = rt.press_mm;
                        self.rt_release_mm = rt.release_mm;
                    }
                }
            }
        }
        self.sampler.send(DeviceCommand::ApplyProfile {
            name,
            flash_op: FlashOp::Normal,
        });
        cx.notify();
    }

    pub fn create_profile(&mut self, blank: bool, cx: &mut Context<Self>) {
        let name = self.new_profile_name.trim().to_string();
        if name.is_empty() {
            self.show_toast(
                self.lang
                    .t("Digite um nome para o perfil", "Enter a profile name first"),
                true,
            );
            cx.notify();
            return;
        }
        let mut prof = Profile::blank(&name);
        if !blank {
            self.snapshot_into_profile(&mut prof);
        }
        if let Ok(path) = profile_path(&profile_dir(), &name) {
            match prof.save(&path) {
                Ok(()) => {
                    self.profiles = list_profiles(&profile_dir());
                    self.selected_profile = Some(name.clone());
                    self.new_profile_name.clear();
                    self.input_new_profile.update(cx, |i, cx| i.set_value("", cx));
                    self.ram_dirty = false;
                    self.active_popover = None;
                    self.sync_tray_state();
                    self.show_toast(
                        format!(
                            "{} '{name}'",
                            self.lang.t("Perfil criado:", "Created profile")
                        ),
                        false,
                    );
                }
                Err(e) => self.show_toast(e, true),
            }
        }
        cx.notify();
    }

    pub fn save_current_profile(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        let Some(name) = self.selected_profile.clone() else {
            self.show_toast(
                self.lang.t(
                    "Selecione ou crie um perfil no cabeçalho primeiro",
                    "Select or create a profile in the header first",
                ),
                true,
            );
            cx.notify();
            return;
        };
        let Ok(path) = profile_path(&profile_dir(), &name) else {
            return;
        };
        let mut prof = Profile::load(&path).unwrap_or_else(|_| Profile::blank(&name));
        prof.name = name.clone();
        self.snapshot_into_profile(&mut prof);

        match prof.save(&path) {
            Ok(()) => {
                self.ram_dirty = false;
                self.show_toast(
                    format!("{} '{name}'", self.lang.t("Perfil salvo:", "Saved profile")),
                    false,
                );
            }
            Err(e) => self.show_toast(e, true),
        }
        cx.notify();
    }

    pub fn rename_profile(&mut self, cx: &mut Context<Self>) {
        let Some(old) = self.selected_profile.clone() else {
            return;
        };
        let new_name = self.new_profile_name.trim().to_string();
        if new_name.is_empty() {
            self.show_toast(
                self.lang.t(
                    "Digite o novo nome no campo acima",
                    "Type the new name in the input box first",
                ),
                true,
            );
            cx.notify();
            return;
        }
        if let (Ok(op), Ok(np)) = (
            profile_path(&profile_dir(), &old),
            profile_path(&profile_dir(), &new_name),
        ) {
            if let Ok(mut prof) = Profile::load(&op) {
                prof.name = new_name.clone();
                if prof.save(&np).is_ok() {
                    let _ = std::fs::remove_file(op);
                    for rule in &mut self.switcher_cfg.rules {
                        if rule.profile == old {
                            rule.profile = new_name.clone();
                        }
                    }
                    if self.switcher_cfg.default_profile.as_deref() == Some(old.as_str()) {
                        self.switcher_cfg.default_profile = Some(new_name.clone());
                    }
                    let _ = self.switcher_cfg.save(&switcher_config_path());
                    self.sampler.send(DeviceCommand::ReloadSwitcher);
                    self.profiles = list_profiles(&profile_dir());
                    self.selected_profile = Some(new_name);
                    self.new_profile_name.clear();
                    self.input_new_profile.update(cx, |i, cx| i.set_value("", cx));
                    self.active_popover = None;
                    self.sync_tray_state();
                    self.show_toast(
                        self.lang.t("Perfil renomeado", "Profile renamed"),
                        false,
                    );
                }
            }
        }
        cx.notify();
    }

    pub fn duplicate_profile(&mut self, cx: &mut Context<Self>) {
        let Some(src) = self.selected_profile.clone() else {
            return;
        };
        let copy_name = format!("{src} Copy");
        if let (Ok(sp), Ok(dp)) = (
            profile_path(&profile_dir(), &src),
            profile_path(&profile_dir(), &copy_name),
        ) {
            if let Ok(mut prof) = Profile::load(&sp) {
                prof.name = copy_name.clone();
                prof.triggers.clear();
                prof.trigger_exe = None;
                prof.trigger_title = None;
                if prof.save(&dp).is_ok() {
                    self.profiles = list_profiles(&profile_dir());
                    self.selected_profile = Some(copy_name);
                    self.active_popover = None;
                    self.sync_tray_state();
                    self.show_toast(
                        self.lang.t("Perfil duplicado", "Profile duplicated"),
                        false,
                    );
                }
            }
        }
        cx.notify();
    }

    pub fn request_delete_profile(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        let Some(name) = self.selected_profile.clone() else {
            return;
        };
        self.confirm_dialog = Some(ConfirmDialog {
            title: self.lang.t("Excluir Perfil", "Delete Profile").to_string(),
            body: format!(
                "{} \"{name}\"? {}",
                self.lang
                    .t("Deseja excluir o perfil", "Permanently delete profile"),
                self.lang.t(
                    "Regras de troca por app vinculadas a ele também serão removidas.",
                    "Any App Trigger rules pointing to it will also be removed.",
                )
            ),
            confirm_label: self.lang.t("Excluir", "Delete").to_string(),
            danger: true,
            action: ConfirmAction::DeleteProfile(name),
        });
        cx.notify();
    }

    pub fn import_profile(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        cx.spawn(async move |this, cx| {
            let picked: Option<PathBuf> = cx
                .background_executor()
                .spawn(async {
                    rfd::FileDialog::new()
                        .add_filter("OpenMAD Profile", &["json"])
                        .pick_file()
                })
                .await;
            if let Some(path) = picked {
                let _ = this.update(cx, |app, cx| app.on_import_profile_picked(path, cx));
            }
        })
        .detach();
        cx.notify();
    }

    fn on_import_profile_picked(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match Profile::load(&path) {
            Ok(mut prof) => {
                let mut name = prof.name.clone();
                let dir = profile_dir();
                if let Ok(existing) = profile_path(&dir, &name) {
                    if existing.exists() {
                        let mut n = 2usize;
                        while profile_path(&dir, &format!("{name} ({n})")).is_ok_and(|p| p.exists())
                        {
                            n += 1;
                        }
                        name = format!("{name} ({n})");
                        prof.name = name.clone();
                    }
                }
                prof.triggers.clear();
                prof.trigger_exe = None;
                prof.trigger_title = None;
                if let Ok(dest) = profile_path(&dir, &name) {
                    match prof.save(&dest) {
                        Ok(()) => {
                            self.profiles = list_profiles(&dir);
                            self.selected_profile = Some(name);
                            self.sync_tray_state();
                            self.show_toast(
                                self.lang.t("Perfil importado", "Profile imported"),
                                false,
                            );
                        }
                        Err(e) => self.show_toast(e, true),
                    }
                }
            }
            Err(e) => self.show_toast(e, true),
        }
        cx.notify();
    }

    pub fn export_profile(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        let Some(name) = self.selected_profile.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let file_name = format!("{name}.json");
            let dest: Option<PathBuf> = cx
                .background_executor()
                .spawn(async move {
                    rfd::FileDialog::new()
                        .set_file_name(&file_name)
                        .add_filter("JSON", &["json"])
                        .save_file()
                })
                .await;
            if let Some(dest) = dest {
                let _ = this.update(cx, |app, cx| {
                    if let Ok(src) = profile_path(&profile_dir(), &name) {
                        if let Ok(prof) = Profile::load(&src) {
                            match prof.save(&dest) {
                                Ok(()) => app.show_toast(
                                    app.lang.t("Perfil exportado", "Profile exported"),
                                    false,
                                ),
                                Err(e) => app.show_toast(e, true),
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    pub fn request_save_profile_onboard(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        if let Some(name) = self.selected_profile.clone() {
            self.confirm_dialog = Some(ConfirmDialog {
                title: self
                    .lang
                    .t("Salvar Perfil na Memória Flash", "Save Profile Onboard")
                    .to_string(),
                body: format!(
                    "{} \"{name}\" {} {}",
                    self.lang.t("Gravar o perfil", "Write profile"),
                    self.lang.t(
                        "na memória interna do teclado (incluindo keymap, se salvo)?",
                        "to onboard flash memory (including its keymap, if stored)?",
                    ),
                    self.lang.t(
                        "Não desconecte o cabo USB durante a gravação.",
                        "Do not unplug USB while writing.",
                    )
                ),
                confirm_label: self
                    .lang
                    .t("Gravar na Flash", "Write to Flash")
                    .to_string(),
                danger: false,
                action: ConfirmAction::SaveProfileOnboard(name),
            });
            cx.notify();
        } else {
            self.request_commit_to_flash(cx);
        }
    }

    // ---- Confirm modal ----

    pub fn accept_confirm_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(dlg) = self.confirm_dialog.take() else {
            return;
        };
        match dlg.action {
            ConfirmAction::DeleteProfile(name) => {
                if let Ok(p) = profile_path(&profile_dir(), &name) {
                    if std::fs::remove_file(p).is_ok() {
                        self.profiles = list_profiles(&profile_dir());
                        self.selected_profile = self.profiles.first().cloned();
                        self.switcher_cfg.rules.retain(|r| r.profile != name);
                        if self.switcher_cfg.default_profile.as_deref() == Some(name.as_str()) {
                            self.switcher_cfg.default_profile = None;
                        }
                        let _ = self.switcher_cfg.save(&switcher_config_path());
                        self.sampler.send(DeviceCommand::ReloadSwitcher);
                        self.sync_tray_state();
                        self.show_toast(
                            format!("{} '{name}'", self.lang.t("Excluído:", "Deleted")),
                            false,
                        );
                    }
                }
            }
            ConfirmAction::CommitToFlash => {
                self.sampler.send(DeviceCommand::CommitToFlash);
                self.ram_dirty = false;
            }
            ConfirmAction::SaveProfileOnboard(name) => {
                let _ = write_onboard_name(&onboard_path(), &name);
                self.sampler.send(DeviceCommand::ApplyProfile {
                    name,
                    flash_op: FlashOp::EraseAndWrite,
                });
                self.ram_dirty = false;
            }
            ConfirmAction::StartCalibration => {
                self.sampler.send(DeviceCommand::StartCalibration);
            }
            ConfirmAction::ResetKeymap => {
                self.sampler.send(DeviceCommand::ResetKeymap);
            }
            ConfirmAction::UnlockBoard(pid) => {
                self.sampler.send(DeviceCommand::UnlockBoard(pid));
            }
        }
        cx.notify();
    }

    // ---- Keymap ----

    pub fn on_keycode_picked(&mut self, kc: u16, cx: &mut Context<Self>) {
        match self.section {
            NavSection::Keys => self.assign_keycode_to_selection(kc),
            NavSection::Advanced => match self.adv_pick_target {
                Some(AdvPickTarget::MtTap) => {
                    self.mt_tap = format!("{kc:#06x}");
                    self.adv_pick_target = None;
                }
                Some(AdvPickTarget::MtHold) => {
                    self.mt_hold = format!("{kc:#06x}");
                    self.adv_pick_target = None;
                }
                Some(AdvPickTarget::Dks(row)) if row < 4 => {
                    let st = self.dks_draft.actions[row].status;
                    self.dks_draft.actions[row] =
                        openmad_core::features::DksAction::from_keycode(kc, st);
                    self.adv_pick_target = None;
                }
                _ => {}
            },
            NavSection::Macros => {
                self.macro_step_val = format!("{kc:#06x}");
                self.input_macro_val
                    .update(cx, |i, cx| i.set_value(self.macro_step_val.clone(), cx));
                self.macro_picker_open = false;
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn assign_custom_hex_keycode(&mut self, cx: &mut Context<Self>) {
        if let Some(kc) = parse_u16_hex_or_dec(&self.custom_hex_input) {
            self.assign_keycode_to_selection(kc);
        } else {
            self.show_toast(
                self.lang.t(
                    "Código HEX inválido (ex: 0x0004)",
                    "Invalid HEX keycode (e.g. 0x0004)",
                ),
                true,
            );
        }
        cx.notify();
    }

    fn assign_keycode_to_selection(&mut self, kc: u16) {
        if self.selected_keys.is_empty() {
            self.show_toast(
                self.lang.t(
                    "Selecione ao menos uma tecla no teclado acima",
                    "Select at least one key on the keyboard first",
                ),
                true,
            );
            return;
        }
        let cols = self.snap.board.cols.max(1);
        let positions: Vec<(usize, usize)> = self
            .selected_keys
            .iter()
            .map(|&idx| (idx / cols, idx % cols))
            .collect();
        self.sampler.send(DeviceCommand::SetKeycodes {
            layer: self.layer,
            positions,
            keycode: kc,
        });
    }

    pub fn capture_profile_keymap(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.selected_profile.clone() else {
            self.show_toast(
                self.lang
                    .t("Selecione um perfil primeiro", "Select a profile first"),
                true,
            );
            cx.notify();
            return;
        };
        let Some(ref cfg) = self.snap.config else {
            return;
        };
        if let Ok(path) = profile_path(&profile_dir(), &name) {
            let mut prof = Profile::load(&path).unwrap_or_else(|_| Profile::blank(&name));
            prof.set_keymap_bytes(
                &cfg.keymap,
                self.snap.board.layers,
                self.snap.board.rows,
                self.snap.board.cols,
            );
            match prof.save(&path) {
                Ok(()) => self.show_toast(
                    format!(
                        "{} '{name}'",
                        self.lang
                            .t("Keymap capturado no perfil", "Keymap saved into")
                    ),
                    false,
                ),
                Err(e) => self.show_toast(e, true),
            }
        }
        cx.notify();
    }

    // ---- Lighting ----

    pub fn on_light_effect_selected(&mut self, eff: u8, cx: &mut Context<Self>) {
        self.light_draft.effect = eff;
        if self.light_draft.speed == 0 {
            self.light_draft.speed = 128;
        }
        self.ram_dirty = true;
        self.sampler.send(DeviceCommand::SetLight(self.light_draft));
        cx.notify();
    }

    pub fn on_light_hsv_changed(&mut self, h: f32, s: f32, v: f32, cx: &mut Context<Self>) {
        self.light_hue = h;
        self.light_sat = s;
        self.light_val = v;
        let (r, g, b) = hsv_to_rgb(h, s, v);
        self.apply_light_color(r, g, b, false, cx);
    }

    pub fn on_light_hex_changed(&mut self, hex: String, cx: &mut Context<Self>) {
        self.light_hex = hex.clone();
        if let Some((r, g, b)) = parse_hex_rgb(&hex) {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            self.light_hue = h;
            self.light_sat = s;
            self.light_val = v;
            self.light_draft.r = r;
            self.light_draft.g = g;
            self.light_draft.b = b;
            self.ram_dirty = true;
            self.sync_input_accents(cx);
            self.dispatch_color_to_device(r, g, b);
        }
        cx.notify();
    }

    pub fn apply_light_color(
        &mut self,
        r: u8,
        g: u8,
        b: u8,
        update_hsv: bool,
        cx: &mut Context<Self>,
    ) {
        self.light_draft.r = r;
        self.light_draft.g = g;
        self.light_draft.b = b;
        self.light_hex = format!("#{r:02X}{g:02X}{b:02X}");
        self.input_light_hex
            .update(cx, |i, cx| i.set_value(self.light_hex.clone(), cx));
        if update_hsv {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            self.light_hue = h;
            self.light_sat = s;
            self.light_val = v;
        }
        self.ram_dirty = true;
        self.sync_input_accents(cx);
        self.dispatch_color_to_device(r, g, b);
        cx.notify();
    }

    fn dispatch_color_to_device(&mut self, r: u8, g: u8, b: u8) {
        if self.light_draft.effect == 1 {
            self.sampler.send(DeviceCommand::SetKeyColors {
                indices: self.target_indices(),
                color: [r, g, b],
            });
            return;
        }
        let supports_color = LIGHT_EFFECTS
            .iter()
            .find(|e| e.id == self.light_draft.effect)
            .is_none_or(|e| e.has_color);
        if !supports_color {
            self.light_draft.effect = 2;
        }
        self.sampler.send(DeviceCommand::SetLight(self.light_draft));
    }

    pub fn paint_selected_keys(&mut self, color: [u8; 3], cx: &mut Context<Self>) {
        let indices = self.target_indices();
        if self.light_draft.effect != 1 {
            self.light_draft.effect = 1;
            self.sampler.send(DeviceCommand::SetLight(self.light_draft));
        }
        self.ram_dirty = true;
        self.sampler
            .send(DeviceCommand::SetKeyColors { indices, color });
        cx.notify();
    }

    // ---- Performance ----

    pub fn apply_perf_preset(
        &mut self,
        actuation: f32,
        rt: bool,
        press: f32,
        release: f32,
        cx: &mut Context<Self>,
    ) {
        self.actuation_mm = actuation;
        self.rt_enabled = rt;
        self.rt_press_mm = press;
        self.rt_release_mm = release;
        self.ram_dirty = true;
        let indices = self.target_indices();
        self.sampler.send(DeviceCommand::SetActuation {
            indices: indices.clone(),
            mm: actuation,
        });
        self.sampler.send(DeviceCommand::SetRapidTrigger {
            indices,
            enabled: rt,
            press_mm: press,
            release_mm: release,
        });
        cx.notify();
    }

    pub fn send_feature_update(
        &mut self,
        mutate: impl FnOnce(&mut KeyboardFeature),
        cx: &mut Context<Self>,
    ) {
        if let Some(ref cfg) = self.snap.config {
            let mut f = cfg.feature;
            mutate(&mut f);
            self.ram_dirty = true;
            self.sampler.send(DeviceCommand::SetFeature(f));
            cx.notify();
        }
    }

    pub fn request_start_calibration(&mut self, cx: &mut Context<Self>) {
        self.confirm_dialog = Some(ConfirmDialog {
            title: self
                .lang
                .t("Iniciar Calibração de Switches?", "Start Switch Calibration?")
                .to_string(),
            body: self
                .lang
                .t(
                    "A calibração redefine os limites dos sensores Hall. Pressione todas as teclas até o fim do curso e depois clique em Finalizar Calibração.",
                    "Calibration recalibrates Hall sensor endpoints. Press every key fully to bottom-out, then click Finish Calibration.",
                )
                .to_string(),
            confirm_label: self.lang.t("Iniciar", "Start").to_string(),
            danger: false,
            action: ConfirmAction::StartCalibration,
        });
        cx.notify();
    }

    // ---- Advanced ----

    pub fn select_adv_slot(&mut self, i: usize, cx: &mut Context<Self>) {
        self.adv_slot = i.min(15);
        self.adv_pick_target = None;
        if let Some(cfg) = self.snap.config.clone() {
            self.sync_adv_slot_from_config(&cfg);
        }
        cx.notify();
    }

    pub fn save_advanced_key(&mut self, cx: &mut Context<Self>) {
        let mode = if self.adv_sub == AdvSubTab::Socd {
            match self.adv_mode {
                AdvancedKeyMode::Socd
                | AdvancedKeyMode::SocdKey1
                | AdvancedKeyMode::SocdKey2
                | AdvancedKeyMode::SocdBalance => self.adv_mode,
                _ => AdvancedKeyMode::Socd,
            }
        } else {
            AdvancedKeyMode::Rs
        };
        let ak = AdvancedKey {
            index: self.adv_slot,
            mode,
            id: 0,
            rs_apc_lv: (self.adv_apc * 100.0).round() as u16,
            gapc_sw: 0,
            rt_sw: u8::from(self.adv_rt),
            key1_row: self.adv_k1_r.parse().unwrap_or(0),
            key1_col: self.adv_k1_c.parse().unwrap_or(0),
            key2_row: self.adv_k2_r.parse().unwrap_or(0),
            key2_col: self.adv_k2_c.parse().unwrap_or(0),
            layer: self.layer as u8,
        };
        self.ram_dirty = true;
        self.sampler.send(DeviceCommand::SetAdvancedKey(ak));
        cx.notify();
    }

    pub fn save_tap_dance(&mut self, cx: &mut Context<Self>) {
        let td = TapDance {
            index: self.adv_slot,
            tap: parse_u16_hex_or_dec(&self.mt_tap).unwrap_or(0),
            hold: parse_u16_hex_or_dec(&self.mt_hold).unwrap_or(0),
            timer_ms: self.mt_timer.parse().unwrap_or(200),
        };
        self.ram_dirty = true;
        self.sampler.send(DeviceCommand::SetTapDance(td));
        cx.notify();
    }

    pub fn clear_tap_dance(&mut self, cx: &mut Context<Self>) {
        self.mt_tap = "0x0000".into();
        self.mt_hold = "0x0000".into();
        self.mt_timer = "200".into();
        self.ram_dirty = true;
        self.sampler
            .send(DeviceCommand::SetTapDance(TapDance::empty(self.adv_slot)));
        cx.notify();
    }

    // ---- Macros ----

    pub fn select_macro_slot(&mut self, slot: usize, cx: &mut Context<Self>) {
        self.macro_slot = slot.min(15);
        self.macro_recording = false;
        if let Some(ref cfg) = self.snap.config {
            self.macro_steps = cfg.macros.get(self.macro_slot).cloned().unwrap_or_default();
        }
        cx.notify();
    }

    pub fn toggle_macro_recording(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.macro_recording = !self.macro_recording;
        self.macro_rec_last = if self.macro_recording {
            window.focus(&self.root_focus, cx);
            Some(Instant::now())
        } else {
            None
        };
        cx.notify();
    }

    pub fn set_macro_step_kind(&mut self, kind: String, cx: &mut Context<Self>) {
        self.macro_step_kind = kind.clone();
        self.active_popover = None;
        let next_val = match kind.as_str() {
            "delay" => {
                if self.macro_step_val.trim().parse::<u32>().is_err() {
                    Some("50".to_string())
                } else {
                    None
                }
            }
            "text" => {
                if self.macro_step_val.starts_with("0x") || self.macro_step_val.starts_with("0X") {
                    Some(String::new())
                } else {
                    None
                }
            }
            _ => {
                if parse_u16_hex_or_dec(&self.macro_step_val).is_none() {
                    Some("0x0004".to_string())
                } else {
                    None
                }
            }
        };
        if let Some(v) = next_val {
            self.macro_step_val = v.clone();
            self.input_macro_val.update(cx, |i, cx| i.set_value(v, cx));
        }
        cx.notify();
    }

    pub fn on_root_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.macro_recording {
            if ev.keystroke.key == "escape" {
                if self.confirm_dialog.is_some() {
                    self.confirm_dialog = None;
                    cx.notify();
                } else if self.diag_output.is_some() {
                    self.diag_output = None;
                    cx.notify();
                } else if self.active_popover.is_some() {
                    self.active_popover = None;
                    cx.notify();
                }
            }
            return;
        }
        if ev.is_held {
            return;
        }
        if let Some(kc) = qmk_from_gpui_key(&ev.keystroke.key) {
            self.push_recorded_macro_step(MacroStep::Down { keycode: kc });
            cx.notify();
        }
    }

    pub fn on_root_key_up(&mut self, ev: &KeyUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.macro_recording {
            return;
        }
        if let Some(kc) = qmk_from_gpui_key(&ev.keystroke.key) {
            self.push_recorded_macro_step(MacroStep::Up { keycode: kc });
            cx.notify();
        }
    }

    fn push_recorded_macro_step(&mut self, step: MacroStep) {
        let now = Instant::now();
        let dt_ms = self
            .macro_rec_last
            .map(|prev| now.duration_since(prev).as_millis() as u32)
            .unwrap_or(0);
        if !self.macro_steps.is_empty() && dt_ms > 5 {
            self.macro_steps.push(MacroStep::Delay {
                delay_ms: dt_ms.min(60_000),
            });
        }
        self.macro_steps.push(step);
        self.macro_rec_last = Some(now);
    }

    pub fn add_macro_step(&mut self, cx: &mut Context<Self>) {
        let step = match self.macro_step_kind.as_str() {
            "delay" => MacroStep::Delay {
                delay_ms: self.macro_step_val.trim().parse().unwrap_or(50),
            },
            "text" => MacroStep::Text {
                text: self.macro_step_val.clone(),
            },
            "down" => MacroStep::Down {
                keycode: parse_u16_hex_or_dec(&self.macro_step_val).unwrap_or(0x04),
            },
            "up" => MacroStep::Up {
                keycode: parse_u16_hex_or_dec(&self.macro_step_val).unwrap_or(0x04),
            },
            _ => MacroStep::Tap {
                keycode: parse_u16_hex_or_dec(&self.macro_step_val).unwrap_or(0x04),
            },
        };
        self.macro_steps.push(step);
        cx.notify();
    }

    // ---- App Trigger ----

    pub fn set_default_profile(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        self.active_popover = None;
        self.switcher_cfg.default_profile = name;
        let _ = self.switcher_cfg.save(&switcher_config_path());
        self.sampler.send(DeviceCommand::ReloadSwitcher);
        self.show_toast(
            self.lang.t(
                "Perfil padrão de fallback atualizado",
                "Default fallback profile updated",
            ),
            false,
        );
        cx.notify();
    }

    pub fn set_fallback_mode(&mut self, mode: FallbackMode, cx: &mut Context<Self>) {
        self.switcher_cfg.fallback_mode = mode;
        if mode != FallbackMode::Disabled && self.switcher_cfg.default_profile.is_none() {
            if let Some(p) = self
                .profiles
                .iter()
                .find(|p| p.eq_ignore_ascii_case("Padrão") || p.eq_ignore_ascii_case("Default"))
            {
                self.switcher_cfg.default_profile = Some(p.clone());
            }
        }
        let _ = self.switcher_cfg.save(&switcher_config_path());
        self.sampler.send(DeviceCommand::ReloadSwitcher);
        let msg = match mode {
            FallbackMode::OnClose => self.lang.t(
                "Voltará ao perfil padrão ao fechar o jogo/app",
                "Will revert to default profile when app closes",
            ),
            FallbackMode::OnUnfocus => self.lang.t(
                "Voltará ao perfil padrão ao trocar de janela",
                "Will revert to default profile on focus change",
            ),
            FallbackMode::Disabled => self.lang.t(
                "Retorno automático ao perfil padrão desativado",
                "Automatic fallback to default profile disabled",
            ),
        };
        self.show_toast(msg, false);
        cx.notify();
    }

    pub fn browse_trigger_exe(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let picked: Option<PathBuf> = cx
                .background_executor()
                .spawn(async { rfd::FileDialog::new().pick_file() })
                .await;
            if let Some(path) = picked {
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    let name = name.to_string();
                    let _ = this.update(cx, |app, cx| {
                        app.trigger_exe = name.clone();
                        app.input_trigger_exe.update(cx, |i, cx| i.set_value(name, cx));
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    pub fn add_trigger_rule(&mut self, cx: &mut Context<Self>) {
        let Some(prof) = self.selected_profile.clone() else {
            self.show_toast(
                self.lang.t(
                    "Selecione ou crie um perfil no cabeçalho primeiro",
                    "Select or create a profile in the header first",
                ),
                true,
            );
            cx.notify();
            return;
        };
        if self.trigger_exe.trim().is_empty() && self.trigger_title.trim().is_empty() {
            self.show_toast(
                self.lang.t(
                    "Informe o executável ou título da janela",
                    "Enter an executable or window title",
                ),
                true,
            );
            cx.notify();
            return;
        }
        self.switcher_cfg.rules.push(Rule {
            profile: prof.clone(),
            exe: self.trigger_exe.trim().to_string(),
            title: self.trigger_title.trim().to_string(),
        });
        let _ = self.switcher_cfg.save(&switcher_config_path());
        self.sync_profile_triggers_from_switcher();
        self.sampler.send(DeviceCommand::ReloadSwitcher);
        self.trigger_exe.clear();
        self.trigger_title.clear();
        self.input_trigger_exe.update(cx, |i, cx| i.set_value("", cx));
        self.input_trigger_title.update(cx, |i, cx| i.set_value("", cx));
        self.show_toast(
            format!(
                "{} '{prof}'",
                self.lang.t("Regra vinculada ao perfil", "Trigger bound to")
            ),
            false,
        );
        cx.notify();
    }

    pub fn sync_profile_triggers_from_switcher(&self) {
        let dir = profile_dir();
        for name in &self.profiles {
            if let Ok(path) = profile_path(&dir, name) {
                if let Ok(mut prof) = Profile::load(&path) {
                    let matching: Vec<TriggerBinding> = self
                        .switcher_cfg
                        .rules
                        .iter()
                        .filter(|r| &r.profile == name)
                        .map(|r| TriggerBinding {
                            exe: r.exe.clone(),
                            title: r.title.clone(),
                        })
                        .collect();
                    if prof.triggers != matching {
                        prof.triggers = matching;
                        prof.trigger_exe = None;
                        prof.trigger_title = None;
                        let _ = prof.save(&path);
                    }
                }
            }
        }
    }

    pub fn refresh_processes(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let list = cx
                .background_executor()
                .spawn(async { list_windowed_processes() })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.processes = list;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn pick_running_process(&mut self, exe: String, cx: &mut Context<Self>) {
        self.trigger_exe = exe.clone();
        self.input_trigger_exe.update(cx, |i, cx| i.set_value(exe, cx));
        cx.notify();
    }

    // ---- System & Diagnostics ----

    pub fn request_unlock_board(&mut self, cx: &mut Context<Self>) {
        let pid = self.snap.board.product_id;
        let name = self.snap.board.name.clone();
        self.confirm_dialog = Some(ConfirmDialog {
            title: self
                .lang
                .t("Desbloquear Escrita na Placa?", "Unlock Board Writes?")
                .to_string(),
            body: format!(
                "{} {name} ({pid:#06x}) {}",
                self.lang.t("O modelo", "Model"),
                self.lang.t(
                    "ainda não foi validado em hardware. Faça um backup ou gere um relatório de placa antes de gravar.",
                    "is unverified on real hardware. Export a backup or run a board diagnostic report before writing.",
                )
            ),
            confirm_label: self.lang.t("Desbloquear", "Unlock").to_string(),
            danger: true,
            action: ConfirmAction::UnlockBoard(pid),
        });
        cx.notify();
    }

    pub fn request_commit_to_flash(&mut self, cx: &mut Context<Self>) {
        self.active_popover = None;
        self.confirm_dialog = Some(ConfirmDialog {
            title: self
                .lang
                .t("Gravar na Memória Flash?", "Write to Keyboard Flash?")
                .to_string(),
            body: self
                .lang
                .t(
                    "Isso persistirá atuação, Rapid Trigger e iluminação na memória não-volátil do teclado. Não desconecte o cabo USB.",
                    "This writes actuation, Rapid Trigger, and lighting to non-volatile flash memory. Do not unplug USB.",
                )
                .to_string(),
            confirm_label: self
                .lang
                .t("Gravar na Flash", "Write to Flash")
                .to_string(),
            danger: false,
            action: ConfirmAction::CommitToFlash,
        });
        cx.notify();
    }

    pub fn export_backup(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let dest = cx
                .background_executor()
                .spawn(async {
                    rfd::FileDialog::new()
                        .set_file_name("openmad-backup.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                })
                .await;
            if let Some(path) = dest {
                let _ = this.update(cx, |app, cx| {
                    app.sampler.send(DeviceCommand::ExportBackup(path));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn restore_backup(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let src = cx
                .background_executor()
                .spawn(async {
                    rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                })
                .await;
            if let Some(path) = src {
                let _ = this.update(cx, |app, cx| {
                    app.sampler.send(DeviceCommand::RestoreBackup {
                        path,
                        commit_flash: false,
                    });
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn confirm_factory_reset(&mut self, cx: &mut Context<Self>) {
        if self.factory_confirm.trim() == "RESET" {
            self.factory_confirm.clear();
            self.input_factory_confirm
                .update(cx, |i, cx| i.set_value("", cx));
            self.sampler.send(DeviceCommand::FactoryReset);
        } else {
            self.show_toast(
                self.lang.t(
                    "Digite RESET no campo de confirmação primeiro",
                    "Type RESET in the confirmation box first",
                ),
                true,
            );
        }
        cx.notify();
    }

    pub fn request_reset_keymap(&mut self, cx: &mut Context<Self>) {
        self.confirm_dialog = Some(ConfirmDialog {
            title: self
                .lang
                .t("Resetar Keymap na EEPROM?", "Reset Keymap in EEPROM?")
                .to_string(),
            body: self
                .lang
                .t(
                    "Restaura o mapa de teclas de fábrica em todas as camadas do teclado.",
                    "Restores the factory keymap across every layer on the keyboard.",
                )
                .to_string(),
            confirm_label: self
                .lang
                .t("Resetar Keymap", "Reset Keymap")
                .to_string(),
            danger: true,
            action: ConfirmAction::ResetKeymap,
        });
        cx.notify();
    }

    pub fn run_diagnostic(&mut self, cx: &mut Context<Self>) {
        if self.diag_running {
            return;
        }
        self.diag_running = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.sampler.send(DeviceCommand::RunDiagnostic {
            write_probe: self.diag_write_probe,
            tx,
        });
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    rx.recv_timeout(Duration::from_secs(30))
                        .unwrap_or_else(|_| Err("Diagnostic timed out".to_string()))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.diag_running = false;
                match res {
                    Ok(out) => app.diag_output = Some(out),
                    Err(e) => app.show_toast(e, true),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn copy_diag_json(&mut self, cx: &mut Context<Self>) {
        if let Some(ref diag) = self.diag_output {
            cx.write_to_clipboard(ClipboardItem::new_string(diag.json.clone()));
            self.show_toast(
                self.lang.t(
                    "JSON copiado para a área de transferência",
                    "JSON copied to clipboard",
                ),
                false,
            );
            cx.notify();
        }
    }

    pub fn open_diag_issue_url(&self) {
        if let Some(ref diag) = self.diag_output {
            let _ = open::that(&diag.issue_url);
        } else {
            let url = format!(
                "https://github.com/{REPO_SLUG}/issues/new?title=Board+Report:+{:#06x}",
                self.snap.board.product_id
            );
            let _ = open::that(url);
        }
    }

    // ---- Settings & Updates ----

    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async { check_for_update() })
                .await;
            let _ = this.update(cx, |app, cx| app.on_update_checked(res, cx));
        })
        .detach();
    }

    fn on_update_checked(&mut self, res: Result<UpdateInfo, String>, cx: &mut Context<Self>) {
        if let Ok(ref u) = res {
            if u.available {
                self.show_toast(
                    format!(
                        "{}: v{}",
                        self.lang.t("Nova versão disponível", "New version available"),
                        u.latest
                    ),
                    false,
                );
            }
        }
        self.update_info = Some(res);
        cx.notify();
    }

    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        if let Some(Ok(info)) = self.update_info.clone() {
            self.update_installing = true;
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move { download_and_apply_update(&info) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.update_installing = false;
                    match res {
                        Ok(msg) => app.show_toast(msg, false),
                        Err(e) => {
                            if let Some(Ok(ref info)) = app.update_info {
                                let _ = open::that(&info.url);
                            }
                            app.show_toast(e, true);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            cx.notify();
        }
    }

    pub fn repush_preview_or_light(&self) {
        if self.led_preview_restore.is_some() {
            self.sampler.send(DeviceCommand::SetLight(self.light_draft));
        }
    }

    pub fn set_gain_channel(&mut self, ch: usize, v: f32, cx: &mut Context<Self>) {
        self.settings.led_gain[ch] = (v * 100.0).round() / 100.0;
        self.sampler
            .send(DeviceCommand::SetGain(self.settings.led_gain));
        self.repush_preview_or_light();
        cx.notify();
    }

    pub fn set_gain_preset(&mut self, gain: [f32; 3], cx: &mut Context<Self>) {
        self.settings.led_gain = gain;
        self.sampler.send(DeviceCommand::SetGain(gain));
        self.repush_preview_or_light();
        self.show_toast(
            self.lang.t("Ganho RGB aplicado", "LED gain preset applied"),
            false,
        );
        cx.notify();
    }

    pub fn preview_led_color(&mut self, rgb: [u8; 3], cx: &mut Context<Self>) {
        if self.led_preview_restore.is_none() {
            self.led_preview_restore = Some(self.light_draft);
        }
        let preview = LightInfo {
            effect: 2,
            speed: 128,
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
            brightness: BRIGHTNESS_MAX,
        };
        self.light_draft = preview;
        self.sampler.send(DeviceCommand::SetLight(preview));
        cx.notify();
    }

    pub fn restore_led_preview(&mut self, cx: &mut Context<Self>) {
        if let Some(prev) = self.led_preview_restore.take() {
            self.light_draft = prev;
            self.sampler.send(DeviceCommand::SetLight(prev));
            cx.notify();
        }
    }

    pub fn set_start_at_login(&mut self, v: bool, cx: &mut Context<Self>) {
        self.settings.start_at_login = set_start_at_login(v);
        let _ = self.settings.save(&settings_path());
        cx.notify();
    }
}

impl Render for OpenMadApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        self.view_shell(window, cx)
    }
}

pub fn qmk_from_gpui_key(key: &str) -> Option<u16> {
    let lower = key.to_ascii_lowercase();
    if lower.len() == 1 {
        let ch = lower.chars().next()?;
        return Some(match ch {
            'a'..='z' => 0x0004 + (ch as u16 - 'a' as u16),
            '1'..='9' => 0x001E + (ch as u16 - '1' as u16),
            '0' => 0x0027,
            ' ' => 0x002C,
            '-' => 0x002D,
            '=' => 0x002E,
            '[' => 0x002F,
            ']' => 0x0030,
            '\\' => 0x0031,
            ';' => 0x0033,
            '\'' => 0x0034,
            '`' => 0x0035,
            ',' => 0x0036,
            '.' => 0x0037,
            '/' => 0x0038,
            _ => return None,
        });
    }
    Some(match lower.as_str() {
        "enter" => 0x0028,
        "escape" => 0x0029,
        "backspace" => 0x002A,
        "tab" => 0x002B,
        "space" => 0x002C,
        "capslock" => 0x0039,
        "f1" => 0x003A,
        "f2" => 0x003B,
        "f3" => 0x003C,
        "f4" => 0x003D,
        "f5" => 0x003E,
        "f6" => 0x003F,
        "f7" => 0x0040,
        "f8" => 0x0041,
        "f9" => 0x0042,
        "f10" => 0x0043,
        "f11" => 0x0044,
        "f12" => 0x0045,
        "insert" => 0x0049,
        "home" => 0x004A,
        "pageup" => 0x004B,
        "delete" => 0x004C,
        "end" => 0x004D,
        "pagedown" => 0x004E,
        "right" => 0x004F,
        "left" => 0x0050,
        "down" => 0x0051,
        "up" => 0x0052,
        "control" => 0x00E0,
        "shift" => 0x00E1,
        "alt" => 0x00E2,
        "platform" | "super" | "meta" => 0x00E3,
        _ => return None,
    })
}

pub(crate) fn parse_u16_hex_or_dec(s: &str) -> Option<u16> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}

pub(crate) fn parse_hex_rgb(s: &str) -> Option<(u8, u8, u8)> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&t[0..2], 16).ok()?;
    let g = u8::from_str_radix(&t[2..4], 16).ok()?;
    let b = u8::from_str_radix(&t[4..6], 16).ok()?;
    Some((r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsers_and_gpui_key_mapping() {
        assert_eq!(parse_u16_hex_or_dec("0x0004"), Some(4));
        assert_eq!(parse_u16_hex_or_dec("200"), Some(200));
        assert_eq!(parse_hex_rgb("#0A84FF"), Some((10, 132, 255)));
        assert_eq!(parse_hex_rgb("invalid"), None);
        assert_eq!(qmk_from_gpui_key("a"), Some(0x0004));
        assert_eq!(qmk_from_gpui_key("enter"), Some(0x0028));
        assert_eq!(qmk_from_gpui_key("shift"), Some(0x00E1));
    }
}
