//! GPU-painted interactive slider row with hitbox-aware dragging, gradient track, numeric pill, and -/+ steppers.

use crate::theme::{
    accent_deep, accent_hover, bg_base, bg_elevated, bg_hover, border_strong, border_subtle,
    font_inter, text_primary, text_secondary, type_scale, with_alpha, R_SM,
};
use crate::ui::icons::{icon, Icon};
use gpui::{
    BorderStyle, Bounds, Corners, DispatchPhase, Edges, FontWeight, HitboxBehavior, Hsla,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Styled, canvas, div, hsla,
    linear_color_stop, linear_gradient, point, prelude::*, px, quad, size,
};
use std::cell::RefCell;
use std::rc::Rc;

pub type ActiveSliderDrag = Rc<RefCell<Option<String>>>;

#[allow(clippy::too_many_arguments)]
fn build_track_canvas<F>(
    id: &'static str,
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    accent: Hsla,
    active_drag: ActiveSliderDrag,
    on_change: F,
) -> gpui::Canvas<gpui::Hitbox>
where
    F: Fn(f32, &mut gpui::Window, &mut gpui::App) + 'static + Clone,
{
    let span = (max - min).max(1e-5);
    let frac = ((value - min) / span).clamp(0.0, 1.0);
    let is_dragging = active_drag.borrow().as_deref() == Some(id);
    let drag_down = Rc::clone(&active_drag);
    let drag_move = Rc::clone(&active_drag);
    let drag_up = Rc::clone(&active_drag);
    let on_down = on_change.clone();
    let on_move = on_change;

    let snap_val = move |x: Pixels, bounds: Bounds<Pixels>| -> f32 {
        let pad = 8.0_f32;
        let track_w = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
        let rel = (f32::from(x - bounds.origin.x) - pad) / track_w;
        let raw = min + rel.clamp(0.0, 1.0) * span;
        let stepped = if step > 0.0 {
            min + ((raw - min) / step).round() * step
        } else {
            raw
        };
        stepped.clamp(min, max)
    };

    canvas(
        move |bounds, window, _cx| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _cx| {
            let pad = px(8.0);
            let track_h = px(6.0);
            let track_w = (bounds.size.width - pad * 2.0).max(px(12.0));
            let cy = bounds.origin.y + bounds.size.height * 0.5;
            let track_y = cy - track_h * 0.5;

            // Background rail
            window.paint_quad(quad(
                Bounds::new(point(bounds.origin.x + pad, track_y), size(track_w, track_h)),
                Corners::all(px(3.0)),
                bg_elevated(),
                Edges::all(px(1.0)),
                border_subtle(),
                BorderStyle::Solid,
            ));

            // Filled gradient rail
            let fill_w = (track_w * frac).max(px(0.0));
            if fill_w > px(2.0) {
                let fill_r = (fill_w * 0.5).min(px(3.0));
                let fill_bg = linear_gradient(
                    90.0,
                    linear_color_stop(accent_deep(accent), 0.0),
                    linear_color_stop(if is_dragging { accent_hover(accent) } else { accent }, 1.0),
                );
                window.paint_quad(quad(
                    Bounds::new(point(bounds.origin.x + pad, track_y), size(fill_w, track_h)),
                    Corners::all(fill_r),
                    fill_bg,
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Knob glow ring when dragging
            let knob_x = bounds.origin.x + pad + track_w * frac;
            if is_dragging {
                let halo_r = px(12.0);
                window.paint_quad(quad(
                    Bounds::new(
                        point(knob_x - halo_r, cy - halo_r),
                        size(halo_r * 2.0, halo_r * 2.0),
                    ),
                    Corners::all(halo_r),
                    with_alpha(accent, 0.24),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Crisp thumb knob
            let knob_r = if is_dragging { px(8.5) } else { px(7.5) };
            window.paint_quad(quad(
                Bounds::new(
                    point(knob_x - knob_r, cy - knob_r),
                    size(knob_r * 2.0, knob_r * 2.0),
                ),
                Corners::all(knob_r),
                hsla(0.0, 0.0, 0.98, 1.0),
                Edges::all(px(if is_dragging { 2.0 } else { 1.5 })),
                if is_dragging { accent } else { with_alpha(accent, 0.85) },
                BorderStyle::Solid,
            ));

            // Hitbox-aware pointer listeners (respects popover/modal occlusion and scroll clipping)
            let id_str = id.to_string();
            let drag_d = Rc::clone(&drag_down);
            let on_d = on_down.clone();
            let hb = hitbox;
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && hb.is_hovered(window)
                {
                    *drag_d.borrow_mut() = Some(id_str.clone());
                    let next = snap_val(ev.position.x, bounds);
                    on_d(next, window, cx);
                    cx.stop_propagation();
                }
            });

            let id_str = id.to_string();
            let drag_m = Rc::clone(&drag_move);
            let on_m = on_move.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && drag_m.borrow().as_deref() == Some(&id_str) {
                    if ev.pressed_button == Some(MouseButton::Left) {
                        let next = snap_val(ev.position.x, bounds);
                        on_m(next, window, cx);
                    } else {
                        *drag_m.borrow_mut() = None;
                        window.refresh();
                    }
                }
            });

            let id_str = id.to_string();
            let drag_u = Rc::clone(&drag_up);
            window.on_mouse_event(move |_ev: &MouseUpEvent, phase, window, _cx| {
                if phase == DispatchPhase::Bubble && drag_u.borrow().as_deref() == Some(&id_str) {
                    *drag_u.borrow_mut() = None;
                    window.refresh();
                }
            });
        },
    )
    .w_full()
    .h(px(26.0))
}

#[allow(clippy::too_many_arguments)]
pub fn slider_row<F>(
    id: &'static str,
    label: impl Into<String>,
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    value_label: impl Into<String>,
    accent: Hsla,
    active_drag: ActiveSliderDrag,
    on_change: F,
) -> impl IntoElement
where
    F: Fn(f32, &mut gpui::Window, &mut gpui::App) + 'static + Clone,
{
    let dec_val = (((value - step) / step).round() * step).clamp(min, max);
    let inc_val = (((value + step) / step).round() * step).clamp(min, max);
    let on_dec = on_change.clone();
    let on_inc = on_change.clone();
    let track_canvas = build_track_canvas(id, min, max, value, step, accent, active_drag, on_change);

    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .w_full()
        .font_family(font_inter())
        .child(
            div()
                .w(px(164.0))
                .flex_shrink_0()
                .text_size(px(type_scale::BODY))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_secondary())
                .child(label.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(80.0))
                .cursor_pointer()
                .child(track_canvas),
        )
        .child(
            div()
                .w(px(74.0))
                .h(px(26.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(R_SM))
                .bg(bg_base())
                .border_1()
                .border_color(border_subtle())
                .text_size(px(type_scale::CAPTION))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_primary())
                .child(value_label.into()),
        )
        .child(
            div()
                .id(gpui::SharedString::from(format!("{id}-dec")))
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(R_SM))
                .bg(bg_elevated())
                .border_1()
                .border_color(border_subtle())
                .cursor_pointer()
                .hover(|h| h.bg(bg_hover()).border_color(border_strong()))
                .on_click(move |_, window, cx| on_dec(dec_val, window, cx))
                .child(icon(Icon::Minus, 12.0, text_secondary())),
        )
        .child(
            div()
                .id(gpui::SharedString::from(format!("{id}-inc")))
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(R_SM))
                .bg(bg_elevated())
                .border_1()
                .border_color(border_subtle())
                .cursor_pointer()
                .hover(|h| h.bg(bg_hover()).border_color(border_strong()))
                .on_click(move |_, window, cx| on_inc(inc_val, window, cx))
                .child(icon(Icon::Plus, 12.0, text_secondary())),
        )
}

/// Compact slider variant for narrow side panels (such as fine RGB channel sliders).
#[allow(clippy::too_many_arguments)]
pub fn compact_slider_row<F>(
    id: &'static str,
    label: impl Into<String>,
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    value_label: impl Into<String>,
    accent: Hsla,
    active_drag: ActiveSliderDrag,
    on_change: F,
) -> impl IntoElement
where
    F: Fn(f32, &mut gpui::Window, &mut gpui::App) + 'static + Clone,
{
    let track_canvas = build_track_canvas(id, min, max, value, step, accent, active_drag, on_change);

    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .w_full()
        .font_family(font_inter())
        .child(
            div()
                .w(px(18.0))
                .flex_shrink_0()
                .text_size(px(type_scale::CAPTION + 0.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(accent)
                .child(label.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(80.0))
                .cursor_pointer()
                .child(track_canvas),
        )
        .child(
            div()
                .w(px(42.0))
                .h(px(24.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(R_SM))
                .bg(bg_base())
                .border_1()
                .border_color(border_subtle())
                .text_size(px(type_scale::CAPTION - 0.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_primary())
                .child(value_label.into()),
        )
}
