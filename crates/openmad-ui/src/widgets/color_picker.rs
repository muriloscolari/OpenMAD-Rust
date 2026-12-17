//! Interactive high-resolution 2D HSV (Saturation x Value + Hue bar) color picker in GPUI.

use crate::theme::{border_strong, border_subtle, rgb8};
use gpui::{
    BorderStyle, Bounds, Corners, DispatchPhase, Edges, HitboxBehavior, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Point, Styled, canvas, div, hsla,
    linear_color_stop, linear_gradient, point, px, quad, size,
};
use std::cell::Cell;
use std::rc::Rc;

const SV_W: f32 = 186.0;
const GAP: f32 = 12.0;
const HUE_W: f32 = 22.0;
const PICKER_H: f32 = 144.0;
const TOTAL_W: f32 = SV_W + GAP + HUE_W;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorDragTarget {
    Sv,
    Hue,
}

pub type ColorDragState = Rc<Cell<Option<ColorDragTarget>>>;

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h = if delta < 1e-5 {
        0.0
    } else if (max - rf).abs() < 1e-5 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() < 1e-5 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };

    let s = if max < 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn render_color_picker<F>(
    hue: f32,
    sat: f32,
    val: f32,
    drag_state: ColorDragState,
    on_change: F,
) -> gpui::Div
where
    F: Fn(f32, f32, f32, &mut gpui::Window, &mut gpui::App) + 'static + Clone,
{
    let drag_down = Rc::clone(&drag_state);
    let drag_move = Rc::clone(&drag_state);
    let drag_up = Rc::clone(&drag_state);
    let on_down = on_change.clone();
    let on_move = on_change;

    let picker = canvas(
        move |bounds, window, _cx| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _cx| {
            let ox = bounds.origin.x;
            let oy = bounds.origin.y;
            let sv_bounds = Bounds::new(point(ox, oy), size(px(SV_W), px(PICKER_H)));
            let hue_bounds = Bounds::new(point(ox + px(SV_W + GAP), oy), size(px(HUE_W), px(PICKER_H)));

            // 1. Smooth GPU-interpolated SV plane using vertical value gradient strips per hue/sat
            // Layer A: Horizontal White -> Pure Hue linear gradient
            let (hr, hg, hb) = hsv_to_rgb(hue, 1.0, 1.0);
            let pure_hue = rgb8(hr, hg, hb);
            let sv_horiz = linear_gradient(
                90.0,
                linear_color_stop(hsla(0.0, 0.0, 1.0, 1.0), 0.0),
                linear_color_stop(pure_hue, 1.0),
            );
            window.paint_quad(quad(
                sv_bounds,
                Corners::all(px(10.0)),
                sv_horiz,
                Edges::all(px(0.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                BorderStyle::Solid,
            ));

            // Layer B: Vertical Transparent -> Black gradient overlay (exact HSV value ramp)
            let sv_vert = linear_gradient(
                180.0,
                linear_color_stop(hsla(0.0, 0.0, 0.0, 0.0), 0.0),
                linear_color_stop(hsla(0.0, 0.0, 0.0, 1.0), 1.0),
            );
            window.paint_quad(quad(
                sv_bounds,
                Corners::all(px(10.0)),
                sv_vert,
                Edges::all(px(1.2)),
                border_strong(),
                BorderStyle::Solid,
            ));

            // SV selector ring
            let sel_x = ox + px((sat.clamp(0.0, 1.0) * SV_W).clamp(6.0, SV_W - 6.0));
            let sel_y = oy + px(((1.0 - val.clamp(0.0, 1.0)) * PICKER_H).clamp(6.0, PICKER_H - 6.0));
            let (cr, cg, cb) = hsv_to_rgb(hue, sat, val);
            // Outer dark halo
            window.paint_quad(quad(
                Bounds::new(point(sel_x - px(8.0), sel_y - px(8.0)), size(px(16.0), px(16.0))),
                Corners::all(px(8.0)),
                hsla(0.0, 0.0, 0.0, 0.55),
                Edges::all(px(0.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                BorderStyle::Solid,
            ));
            // Inner crisp white ring with active color core
            window.paint_quad(quad(
                Bounds::new(point(sel_x - px(6.5), sel_y - px(6.5)), size(px(13.0), px(13.0))),
                Corners::all(px(6.5)),
                rgb8(cr, cg, cb),
                Edges::all(px(2.0)),
                hsla(0.0, 0.0, 1.0, 1.0),
                BorderStyle::Solid,
            ));

            // 2. Smooth vertical Rainbow Hue bar (6 smooth GPU gradient segments)
            let stops: [(f32, (u8, u8, u8)); 7] = [
                (0.0, (255, 0, 0)),
                (1.0 / 6.0, (255, 255, 0)),
                (2.0 / 6.0, (0, 255, 0)),
                (3.0 / 6.0, (0, 255, 255)),
                (4.0 / 6.0, (0, 0, 255)),
                (5.0 / 6.0, (255, 0, 255)),
                (1.0, (255, 0, 0)),
            ];
            let seg_h = PICKER_H / 6.0;
            for i in 0..6 {
                let (r0, g0, b0) = stops[i].1;
                let (r1, g1, b1) = stops[i + 1].1;
                let y0 = oy + px(i as f32 * seg_h);
                let corners = if i == 0 {
                    Corners {
                        top_left: px(7.0),
                        top_right: px(7.0),
                        bottom_right: px(0.0),
                        bottom_left: px(0.0),
                    }
                } else if i == 5 {
                    Corners {
                        top_left: px(0.0),
                        top_right: px(0.0),
                        bottom_right: px(7.0),
                        bottom_left: px(7.0),
                    }
                } else {
                    Corners::all(px(0.0))
                };
                let grad = linear_gradient(
                    180.0,
                    linear_color_stop(rgb8(r0, g0, b0), 0.0),
                    linear_color_stop(rgb8(r1, g1, b1), 1.0),
                );
                window.paint_quad(quad(
                    Bounds::new(
                        point(hue_bounds.origin.x, y0),
                        size(px(HUE_W), px(seg_h + 0.6)),
                    ),
                    corners,
                    grad,
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Hue bar outer border
            window.paint_quad(quad(
                hue_bounds,
                Corners::all(px(7.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                Edges::all(px(1.0)),
                border_subtle(),
                BorderStyle::Solid,
            ));

            // Hue thumb pill
            let hy = oy + px(((hue.rem_euclid(360.0) / 360.0) * PICKER_H).clamp(4.0, PICKER_H - 4.0));
            window.paint_quad(quad(
                Bounds::new(
                    point(hue_bounds.origin.x - px(2.0), hy - px(3.5)),
                    size(px(HUE_W + 4.0), px(7.0)),
                ),
                Corners::all(px(4.0)),
                hsla(0.0, 0.0, 1.0, 0.96),
                Edges::all(px(1.2)),
                hsla(0.0, 0.0, 0.0, 0.65),
                BorderStyle::Solid,
            ));

            // Interaction helpers
            let sv_from_pos = move |pos: Point<gpui::Pixels>| -> (f32, f32, f32) {
                let s = (f32::from(pos.x - sv_bounds.origin.x) / SV_W).clamp(0.0, 1.0);
                let v = (1.0 - (f32::from(pos.y - sv_bounds.origin.y) / PICKER_H)).clamp(0.0, 1.0);
                (hue, s, v)
            };
            let hue_from_pos = move |pos: Point<gpui::Pixels>| -> (f32, f32, f32) {
                let h = ((f32::from(pos.y - hue_bounds.origin.y) / PICKER_H).clamp(0.0, 1.0)) * 359.9;
                (h, sat, val)
            };

            let dd = Rc::clone(&drag_down);
            let od = on_down.clone();
            let hb = hitbox;
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && hb.is_hovered(window)
                {
                    if sv_bounds.contains(&ev.position) {
                        dd.set(Some(ColorDragTarget::Sv));
                        let (h, s, v) = sv_from_pos(ev.position);
                        od(h, s, v, window, cx);
                        cx.stop_propagation();
                    } else if hue_bounds.contains(&ev.position) {
                        dd.set(Some(ColorDragTarget::Hue));
                        let (h, s, v) = hue_from_pos(ev.position);
                        od(h, s, v, window, cx);
                        cx.stop_propagation();
                    }
                }
            });

            let dm = Rc::clone(&drag_move);
            let om = on_move.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    if let Some(target) = dm.get() {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            let (h, s, v) = match target {
                                ColorDragTarget::Sv => sv_from_pos(ev.position),
                                ColorDragTarget::Hue => hue_from_pos(ev.position),
                            };
                            om(h, s, v, window, cx);
                        } else {
                            dm.set(None);
                            window.refresh();
                        }
                    }
                }
            });

            let du = Rc::clone(&drag_up);
            window.on_mouse_event(move |_ev: &MouseUpEvent, phase, window, _cx| {
                if phase == DispatchPhase::Bubble && du.get().is_some() {
                    du.set(None);
                    window.refresh();
                }
            });
        },
    )
    .w(px(TOTAL_W))
    .h(px(PICKER_H));

    div().cursor_pointer().child(picker)
}
