//! Interactive 3D-sculpted CNC keyboard matrix widget rendered directly on GPU via GPUI canvas.

use crate::theme::{
    amber_warn, border_strong, border_subtle, cyan_rt, font_inter, green_ok, mix_hsla, rgb8,
    text_primary, text_secondary, with_alpha,
};
use crate::widgets::color_picker::hsv_to_rgb;
use gpui::{
    BorderStyle, Bounds, Corners, DispatchPhase, Edges, Font, FontWeight, HitboxBehavior, Hsla,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, SharedString, Size, Styled,
    TextAlign, TextRun, canvas, div, hsla, linear_color_stop, linear_gradient, point, px, quad,
    size,
};
use openmad_core::features::{AdvancedKey, RapidTrigger};
use openmad_core::keycodes;
use openmad_core::protocol::AdvancedKeyMode;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Debug, Clone, Copy)]
pub struct KeyCap {
    pub row: usize,
    pub col: usize,
    pub width_u: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardViewMode {
    Keymap,
    Lighting,
    Performance,
    Advanced,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyboardEvent {
    pub index: usize,
    pub toggle: bool,
}

pub type HoverKeyState = Rc<Cell<Option<usize>>>;

pub fn build_layout(rows: usize, cols: usize, populated: &[bool]) -> Vec<Vec<KeyCap>> {
    if rows == 5 && cols == 15 {
        let l65 = layout_65();
        if layout_fits(&l65, populated, cols) {
            return l65;
        }
    } else if rows == 5 && cols == 14 {
        let l60 = layout_60();
        if layout_fits(&l60, populated, cols) {
            return l60;
        }
    }
    grid_layout(rows, cols, populated)
}

fn layout_fits(layout: &[Vec<KeyCap>], populated: &[bool], cols: usize) -> bool {
    if populated.is_empty() {
        return true;
    }
    layout.iter().flatten().all(|k| {
        let idx = k.row * cols + k.col;
        populated.get(idx).copied().unwrap_or(true)
    })
}

fn grid_layout(rows: usize, cols: usize, populated: &[bool]) -> Vec<Vec<KeyCap>> {
    (0..rows)
        .map(|r| {
            (0..cols)
                .filter(|&c| {
                    let idx = r * cols + c;
                    populated.is_empty() || populated.get(idx).copied().unwrap_or(true)
                })
                .map(|c| KeyCap {
                    row: r,
                    col: c,
                    width_u: 1.0,
                })
                .collect()
        })
        .collect()
}

fn layout_65() -> Vec<Vec<KeyCap>> {
    vec![
        (0..13)
            .map(|c| KeyCap { row: 0, col: c, width_u: 1.0 })
            .chain([
                KeyCap { row: 0, col: 13, width_u: 2.0 },
                KeyCap { row: 0, col: 14, width_u: 1.0 },
            ])
            .collect(),
        [KeyCap { row: 1, col: 0, width_u: 1.5 }]
            .into_iter()
            .chain((1..13).map(|c| KeyCap { row: 1, col: c, width_u: 1.0 }))
            .chain([
                KeyCap { row: 1, col: 13, width_u: 1.5 },
                KeyCap { row: 1, col: 14, width_u: 1.0 },
            ])
            .collect(),
        [KeyCap { row: 2, col: 0, width_u: 1.75 }]
            .into_iter()
            .chain((1..12).map(|c| KeyCap { row: 2, col: c, width_u: 1.0 }))
            .chain([
                KeyCap { row: 2, col: 13, width_u: 2.25 },
                KeyCap { row: 2, col: 14, width_u: 1.0 },
            ])
            .collect(),
        [KeyCap { row: 3, col: 0, width_u: 2.25 }]
            .into_iter()
            .chain((2..12).map(|c| KeyCap { row: 3, col: c, width_u: 1.0 }))
            .chain([
                KeyCap { row: 3, col: 12, width_u: 1.75 },
                KeyCap { row: 3, col: 13, width_u: 1.0 },
                KeyCap { row: 3, col: 14, width_u: 1.0 },
            ])
            .collect(),
        vec![
            KeyCap { row: 4, col: 0, width_u: 1.25 },
            KeyCap { row: 4, col: 1, width_u: 1.25 },
            KeyCap { row: 4, col: 2, width_u: 1.25 },
            KeyCap { row: 4, col: 6, width_u: 6.25 },
            KeyCap { row: 4, col: 9, width_u: 1.0 },
            KeyCap { row: 4, col: 10, width_u: 1.0 },
            KeyCap { row: 4, col: 11, width_u: 1.0 },
            KeyCap { row: 4, col: 12, width_u: 1.0 },
            KeyCap { row: 4, col: 13, width_u: 1.0 },
            KeyCap { row: 4, col: 14, width_u: 1.0 },
        ],
    ]
}

fn layout_60() -> Vec<Vec<KeyCap>> {
    vec![
        (0..13)
            .map(|c| KeyCap { row: 0, col: c, width_u: 1.0 })
            .chain([KeyCap { row: 0, col: 13, width_u: 2.0 }])
            .collect(),
        [KeyCap { row: 1, col: 0, width_u: 1.5 }]
            .into_iter()
            .chain((1..13).map(|c| KeyCap { row: 1, col: c, width_u: 1.0 }))
            .chain([KeyCap { row: 1, col: 13, width_u: 1.5 }])
            .collect(),
        [KeyCap { row: 2, col: 0, width_u: 1.75 }]
            .into_iter()
            .chain((1..12).map(|c| KeyCap { row: 2, col: c, width_u: 1.0 }))
            .chain([KeyCap { row: 2, col: 13, width_u: 2.25 }])
            .collect(),
        [KeyCap { row: 3, col: 0, width_u: 2.25 }]
            .into_iter()
            .chain((2..12).map(|c| KeyCap { row: 3, col: c, width_u: 1.0 }))
            .chain([KeyCap { row: 3, col: 13, width_u: 2.75 }])
            .collect(),
        vec![
            KeyCap { row: 4, col: 0, width_u: 1.25 },
            KeyCap { row: 4, col: 1, width_u: 1.25 },
            KeyCap { row: 4, col: 2, width_u: 1.25 },
            KeyCap { row: 4, col: 6, width_u: 6.25 },
            KeyCap { row: 4, col: 10, width_u: 1.25 },
            KeyCap { row: 4, col: 11, width_u: 1.25 },
            KeyCap { row: 4, col: 12, width_u: 1.25 },
            KeyCap { row: 4, col: 13, width_u: 1.25 },
        ],
    ]
}

pub fn actuation_heatmap_color(apc: f32) -> Hsla {
    if apc <= 0.80 {
        rgb8(46, 173, 250) // cyan-blue
    } else if apc <= 1.60 {
        rgb8(61, 204, 122) // emerald
    } else if apc <= 2.30 {
        rgb8(140, 148, 168) // slate
    } else {
        rgb8(245, 158, 41) // amber-orange
    }
}

pub struct KeyboardRenderData {
    pub rows: usize,
    pub cols: usize,
    pub populated: Vec<bool>,
    pub selected: BTreeSet<usize>,
    pub mode: BoardViewMode,
    pub layer: usize,
    pub keymap: Vec<u8>,
    pub actuation: Vec<f32>,
    pub rapid_trigger: Vec<RapidTrigger>,
    pub trip_mm: Vec<f32>,
    pub adc_raw: Vec<u16>,
    pub calibration_view: bool,
    pub key_colors: Vec<[u8; 3]>,
    pub light_effect: u8,
    pub light_color: [u8; 3],
    pub advanced_keys: Vec<AdvancedKey>,
    pub adv_pair_highlight: Option<((usize, usize), (usize, usize))>,
    pub accent: Hsla,
}

fn compute_key_rects(
    layout: &[Vec<KeyCap>],
    cols: usize,
    bounds: Bounds<Pixels>,
) -> Vec<(usize, Bounds<Pixels>)> {
    let bw = f32::from(bounds.size.width);
    let bh = f32::from(bounds.size.height);
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);

    let pad = 14.0_f32;
    let gap = 5.0_f32;
    let max_u: f32 = layout
        .iter()
        .map(|r| r.iter().map(|k| k.width_u).sum::<f32>())
        .fold(15.0_f32, f32::max);
    let avail_w = (bw - pad * 2.0).max(200.0);
    let unit = ((avail_w - (max_u - 1.0) * gap) / max_u).clamp(24.0, 56.0);
    let row_h = ((bh - pad * 2.0 - gap * (layout.len().saturating_sub(1) as f32))
        / (layout.len().max(1) as f32))
        .clamp(28.0, 46.0);

    let total_w = max_u * unit;
    let start_x = ox + ((bw - total_w) * 0.5).max(pad);
    let total_h = (layout.len() as f32) * row_h + (layout.len().saturating_sub(1) as f32) * gap;
    let start_y = oy + ((bh - total_h) * 0.5).max(pad);

    let mut rects = Vec::new();
    for (r_idx, row) in layout.iter().enumerate() {
        let mut x = start_x;
        let y = start_y + (r_idx as f32) * (row_h + gap);
        for k in row {
            let w = (k.width_u * unit - gap).max(14.0);
            let idx = k.row * cols + k.col;
            rects.push((
                idx,
                Bounds::new(point(px(x), px(y)), size(px(w), px(row_h))),
            ));
            x += k.width_u * unit;
        }
    }
    rects
}

pub fn render_keyboard<F>(
    data: KeyboardRenderData,
    hover_state: HoverKeyState,
    on_event: F,
) -> gpui::Div
where
    F: Fn(KeyboardEvent, &mut gpui::Window, &mut gpui::App) + 'static + Clone,
{
    let layout = build_layout(data.rows, data.cols, &data.populated);
    let height = ((data.rows as f32) * 44.0 + 28.0).min(254.0);
    let hovered_now = hover_state.get();
    let hover_move = Rc::clone(&hover_state);

    let board = canvas(
        move |bounds, window, _cx| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            // Recessed CNC anodized aluminum chassis
            let chassis_bg = linear_gradient(
                180.0,
                linear_color_stop(rgb8(13, 14, 20), 0.0),
                linear_color_stop(rgb8(9, 10, 15), 1.0),
            );
            window.paint_quad(quad(
                bounds,
                Corners::all(px(14.0)),
                chassis_bg,
                Edges::all(px(1.0)),
                border_subtle(),
                BorderStyle::Solid,
            ));

            // Inner subtle bevel rim at top of chassis
            window.paint_quad(quad(
                Bounds::new(
                    point(bounds.origin.x + px(14.0), bounds.origin.y + px(1.0)),
                    size(bounds.size.width - px(28.0), px(1.0)),
                ),
                Corners::all(px(0.0)),
                hsla(0.0, 0.0, 1.0, 0.06),
                Edges::all(px(0.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                BorderStyle::Solid,
            ));

            let rects = compute_key_rects(&layout, data.cols.max(1), bounds);
            let decoded_km = if !data.keymap.is_empty() {
                keycodes::decode_keymap(&data.keymap, data.layer, data.rows, data.cols)
            } else {
                Vec::new()
            };

            let font_med = Font {
                family: font_inter(),
                weight: FontWeight::MEDIUM,
                ..Default::default()
            };
            let font_semi = Font {
                family: font_inter(),
                weight: FontWeight::SEMIBOLD,
                ..Default::default()
            };
            let font_reg = Font {
                family: font_inter(),
                weight: FontWeight::NORMAL,
                ..Default::default()
            };

            for &(idx, rect) in &rects {
                let is_selected = data.selected.contains(&idx);
                let is_hovered = hovered_now == Some(idx);

                let r = idx / data.cols.max(1);
                let c = idx % data.cols.max(1);

                let lighting_rgb: Option<[u8; 3]> = if data.mode == BoardViewMode::Lighting {
                    match data.light_effect {
                        0 => None,
                        1 => data.key_colors.get(idx).copied(),
                        4 | 5 | 13 | 19 | 23 | 25 | 30 | 39 => {
                            let hue = ((c as f32 + r as f32 * 0.42) / (data.cols.max(1) as f32))
                                * 360.0;
                            let (rr, gg, bb) = hsv_to_rgb(hue, 0.88, 1.0);
                            Some([rr, gg, bb])
                        }
                        _ => Some(data.light_color),
                    }
                } else {
                    None
                };

                // Underglow halo in Lighting mode or when selected
                if let Some([lr, lg, lb]) = lighting_rgb {
                    if lr > 8 || lg > 8 || lb > 8 {
                        let glow_bounds = Bounds::new(
                            point(rect.origin.x - px(1.5), rect.origin.y - px(1.0)),
                            Size::new(rect.size.width + px(3.0), rect.size.height + px(2.5)),
                        );
                        window.paint_quad(quad(
                            glow_bounds,
                            Corners::all(px(9.0)),
                            with_alpha(rgb8(lr, lg, lb), 0.22),
                            Edges::all(px(0.0)),
                            hsla(0.0, 0.0, 0.0, 0.0),
                            BorderStyle::Solid,
                        ));
                    }
                } else if is_selected {
                    let glow_bounds = Bounds::new(
                        point(rect.origin.x - px(1.5), rect.origin.y - px(1.0)),
                        Size::new(rect.size.width + px(3.0), rect.size.height + px(2.5)),
                    );
                    window.paint_quad(quad(
                        glow_bounds,
                        Corners::all(px(9.0)),
                        with_alpha(data.accent, 0.26),
                        Edges::all(px(0.0)),
                        hsla(0.0, 0.0, 0.0, 0.0),
                        BorderStyle::Solid,
                    ));
                }

                // Layer 1: Keycap 3D skirt / bottom bezel
                let mut skirt_color = if is_selected {
                    with_alpha(data.accent, 0.55)
                } else if is_hovered {
                    rgb8(36, 39, 51)
                } else {
                    rgb8(21, 22, 30)
                };
                if let Some([lr, lg, lb]) = lighting_rgb {
                    if lr > 0 || lg > 0 || lb > 0 {
                        skirt_color = mix_hsla(skirt_color, rgb8(lr, lg, lb), 0.45);
                    }
                }

                // Advanced badge check
                let mut adv_badge: Option<(&'static str, Hsla)> = None;
                if data.mode == BoardViewMode::Advanced {
                    for ak in &data.advanced_keys {
                        if !ak.is_active() {
                            continue;
                        }
                        let is_k1 = ak.key1_row as usize == r && ak.key1_col as usize == c;
                        let is_k2 = ak.key2_row as usize == r && ak.key2_col as usize == c;
                        if is_k1 || is_k2 {
                            let lbl = match ak.mode {
                                AdvancedKeyMode::Rs => "RS",
                                AdvancedKeyMode::Oks => "OKS",
                                AdvancedKeyMode::None => "",
                                _ => "SOCD",
                            };
                            adv_badge = Some((lbl, amber_warn()));
                            break;
                        }
                    }
                    if let Some(((k1r, k1c), (k2r, k2c))) = data.adv_pair_highlight {
                        if r == k1r && c == k1c {
                            adv_badge = Some(("K1", data.accent));
                        } else if r == k2r && c == k2c {
                            adv_badge = Some(("K2", green_ok()));
                        }
                    }
                }

                let border_color = if is_selected {
                    data.accent
                } else if let Some((_, col)) = adv_badge {
                    col
                } else if is_hovered {
                    border_strong()
                } else {
                    border_subtle()
                };
                let border_w = if is_selected || adv_badge.is_some() {
                    px(1.8)
                } else {
                    px(1.0)
                };

                window.paint_quad(quad(
                    rect,
                    Corners::all(px(7.5)),
                    skirt_color,
                    Edges::all(border_w),
                    border_color,
                    BorderStyle::Solid,
                ));

                // Layer 2: Sculpted inner keycap dish
                let top_rect = Bounds::new(
                    point(rect.origin.x + px(2.5), rect.origin.y + px(1.5)),
                    Size::new(
                        (rect.size.width - px(5.0)).max(px(6.0)),
                        (rect.size.height - px(5.5)).max(px(6.0)),
                    ),
                );

                let mut top_bg = if is_selected {
                    mix_hsla(rgb8(30, 32, 42), data.accent, 0.28)
                } else if is_hovered {
                    rgb8(48, 51, 66)
                } else {
                    rgb8(35, 37, 48)
                };

                if let Some([lr, lg, lb]) = lighting_rgb {
                    if lr > 0 || lg > 0 || lb > 0 {
                        top_bg = mix_hsla(top_bg, rgb8(lr, lg, lb), 0.34);
                    }
                }

                if data.mode == BoardViewMode::Performance {
                    if data.calibration_view {
                        let is_cal = data.populated.get(idx).copied().unwrap_or(false);
                        let cal_tint = if is_cal { green_ok() } else { amber_warn() };
                        top_bg = mix_hsla(top_bg, cal_tint, 0.20);
                    } else if let Some(&apc) = data.actuation.get(idx) {
                        top_bg = mix_hsla(top_bg, actuation_heatmap_color(apc), 0.17);
                    }
                }

                if let Some((_, col)) = adv_badge {
                    top_bg = mix_hsla(top_bg, col, 0.26);
                }

                let top_dish_grad = linear_gradient(
                    180.0,
                    linear_color_stop(mix_hsla(top_bg, hsla(0.0, 0.0, 1.0, 1.0), 0.06), 0.0),
                    linear_color_stop(top_bg, 1.0),
                );
                window.paint_quad(quad(
                    top_rect,
                    Corners::all(px(5.5)),
                    top_dish_grad,
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));

                // Top specular micro-highlight
                if top_rect.size.width > px(14.0) {
                    window.paint_quad(quad(
                        Bounds::new(
                            point(top_rect.origin.x + px(4.0), top_rect.origin.y + px(0.5)),
                            size(top_rect.size.width - px(8.0), px(1.0)),
                        ),
                        Corners::all(px(1.0)),
                        hsla(0.0, 0.0, 1.0, 0.13),
                        Edges::all(px(0.0)),
                        hsla(0.0, 0.0, 0.0, 0.0),
                        BorderStyle::Solid,
                    ));
                }

                // Live analog travel fill & Rapid Trigger cyan indicator in Performance mode
                if data.mode == BoardViewMode::Performance {
                    if let Some(&mm) = data.trip_mm.get(idx) {
                        if mm > 0.04 {
                            let frac = (mm / 3.5).clamp(0.0, 1.0);
                            let fill_h = (top_rect.size.height * frac).max(px(4.0));
                            window.paint_quad(quad(
                                Bounds::new(
                                    point(
                                        top_rect.origin.x,
                                        top_rect.origin.y + top_rect.size.height - fill_h,
                                    ),
                                    size(top_rect.size.width, fill_h),
                                ),
                                Corners::all(px(5.0)),
                                with_alpha(green_ok(), 0.45),
                                Edges::all(px(0.0)),
                                hsla(0.0, 0.0, 0.0, 0.0),
                                BorderStyle::Solid,
                            ));
                        }
                    }
                    if !data.calibration_view
                        && data.rapid_trigger.get(idx).is_some_and(|rt| rt.enabled)
                    {
                        window.paint_quad(quad(
                            Bounds::new(
                                point(
                                    top_rect.origin.x + top_rect.size.width - px(7.5),
                                    top_rect.origin.y + px(3.0),
                                ),
                                size(px(5.0), px(5.0)),
                            ),
                            Corners::all(px(2.5)),
                            cyan_rt(),
                            Edges::all(px(0.0)),
                            hsla(0.0, 0.0, 0.0, 0.0),
                            BorderStyle::Solid,
                        ));
                    }
                }

                // Key legend text
                let top_label = decoded_km
                    .get(r)
                    .and_then(|row| row.get(c))
                    .map(|&kc| keycodes::label(kc))
                    .unwrap_or_else(|| format!("{r},{c}"));
                let has_sub = data.mode == BoardViewMode::Performance || adv_badge.is_some();

                let lbl_shared = SharedString::from(top_label);
                let lbl_size = if lbl_shared.len() > 4 { px(9.5) } else { px(11.0) };
                let run = TextRun {
                    len: lbl_shared.len(),
                    font: if is_selected { font_semi.clone() } else { font_med.clone() },
                    color: if is_selected {
                        hsla(0.0, 0.0, 1.0, 1.0)
                    } else {
                        text_primary()
                    },
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(lbl_shared, lbl_size, &[run], None);
                let ly = if has_sub {
                    top_rect.origin.y + top_rect.size.height * 0.14
                } else {
                    top_rect.origin.y + (top_rect.size.height - px(13.0)) * 0.5
                };
                let _ = shaped.paint(
                    point(
                        top_rect.origin.x + (top_rect.size.width - shaped.width) * 0.5,
                        ly,
                    ),
                    px(13.0),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );

                // Secondary legend (badge / ADC / actuation or live mm)
                let sub_info: Option<(String, Hsla, bool)> =
                    if let Some((badge_txt, badge_col)) = adv_badge {
                        Some((badge_txt.to_string(), badge_col, true))
                    } else if data.mode == BoardViewMode::Performance {
                        if data.calibration_view {
                            data.adc_raw
                                .get(idx)
                                .map(|&adc| (format!("{adc}"), text_secondary(), false))
                        } else if let Some(&apc) = data.actuation.get(idx) {
                            let trip = data.trip_mm.get(idx).copied().unwrap_or(0.0);
                            if trip > 0.04 {
                                Some((format!("{trip:.2}"), green_ok(), true))
                            } else {
                                let col = if apc > 1.60 && apc <= 2.30 {
                                    text_secondary()
                                } else {
                                    actuation_heatmap_color(apc)
                                };
                                Some((format!("{apc:.2}"), col, false))
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                if let Some((sub_txt, sub_col, bold)) = sub_info {
                    let sub_shared = SharedString::from(sub_txt);
                    let run = TextRun {
                        len: sub_shared.len(),
                        font: if bold { font_semi.clone() } else { font_reg.clone() },
                        color: sub_col,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window
                        .text_system()
                        .shape_line(sub_shared, px(8.8), &[run], None);
                    let _ = shaped.paint(
                        point(
                            top_rect.origin.x + (top_rect.size.width - shaped.width) * 0.5,
                            top_rect.origin.y + top_rect.size.height * 0.58,
                        ),
                        px(11.0),
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
            }

            // Mouse hover & click hit-testing (respecting occlusion & scroll clipping via hitbox)
            let rects_hover = rects.clone();
            let hm = Rc::clone(&hover_move);
            let hb_hover = hitbox.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, _cx| {
                if phase == DispatchPhase::Bubble {
                    let next = if hb_hover.is_hovered(window) {
                        rects_hover
                            .iter()
                            .find(|(_, r)| r.contains(&ev.position))
                            .map(|(i, _)| *i)
                    } else {
                        None
                    };
                    if hm.get() != next {
                        hm.set(next);
                        window.refresh();
                    }
                }
            });

            let on_click = on_event.clone();
            let hb_click = hitbox;
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && hb_click.is_hovered(window)
                {
                    if let Some((idx, _)) = rects.iter().find(|(_, r)| r.contains(&ev.position)) {
                        let toggle =
                            ev.modifiers.control || ev.modifiers.platform || ev.modifiers.shift;
                        on_click(KeyboardEvent { index: *idx, toggle }, window, cx);
                        cx.stop_propagation();
                    }
                }
            });
        },
    )
    .w_full()
    .h(px(height));

    div().w_full().cursor_pointer().child(board)
}
