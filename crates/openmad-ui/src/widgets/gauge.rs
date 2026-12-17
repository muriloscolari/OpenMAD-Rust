//! Live travel gauge bar (0.00 mm - 3.50 mm) with actuation threshold and deadband shading.

use crate::theme::{
    accent_deep, accent_hover, bg_elevated, border_subtle, green_ok, with_alpha,
};
use gpui::{
    BorderStyle, Bounds, Corners, Edges, Hsla, ParentElement, Styled, canvas, div, hsla,
    linear_color_stop, linear_gradient, point, px, quad, size,
};

pub fn render_travel_gauge(
    live_mm: f32,
    peak_mm: f32,
    actuation_mm: f32,
    dead_top_mm: f32,
    dead_bot_mm: f32,
    accent: Hsla,
) -> gpui::Div {
    let bar = canvas(
        move |_bounds, _window, _cx| {},
        move |bounds, _, window, _cx| {
            let w = bounds.size.width;
            let h = bounds.size.height;
            let ox = bounds.origin.x;
            let oy = bounds.origin.y;

            // Track background
            window.paint_quad(quad(
                bounds,
                Corners::all(px(10.0)),
                bg_elevated(),
                Edges::all(px(1.0)),
                border_subtle(),
                BorderStyle::Solid,
            ));

            // Top dead-band shading
            if dead_top_mm > 0.01 {
                let dz_w = (w * (dead_top_mm / 3.5).clamp(0.0, 0.35)).max(px(6.0));
                let r = (dz_w * 0.5).min(px(10.0));
                window.paint_quad(quad(
                    Bounds::new(point(ox, oy), size(dz_w, h)),
                    Corners {
                        top_left: r,
                        bottom_left: r,
                        top_right: px(0.0),
                        bottom_right: px(0.0),
                    },
                    hsla(0.0, 0.0, 1.0, 0.06),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Bottom dead-band shading
            if dead_bot_mm > 0.01 {
                let dz_w = (w * (dead_bot_mm / 3.5).clamp(0.0, 0.35)).max(px(6.0));
                let r = (dz_w * 0.5).min(px(10.0));
                window.paint_quad(quad(
                    Bounds::new(point(ox + w - dz_w, oy), size(dz_w, h)),
                    Corners {
                        top_left: px(0.0),
                        bottom_left: px(0.0),
                        top_right: r,
                        bottom_right: r,
                    },
                    hsla(0.0, 0.0, 1.0, 0.06),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Peak ghost fill
            let peak_frac = (peak_mm / 3.5).clamp(0.0, 1.0);
            if peak_frac > 0.01 {
                let peak_w = (w * peak_frac).max(px(8.0));
                window.paint_quad(quad(
                    Bounds::new(point(ox, oy), size(peak_w, h)),
                    Corners::all(px(10.0)),
                    with_alpha(accent, 0.24),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Live travel fill with smooth horizontal gradient
            let live_frac = (live_mm / 3.5).clamp(0.0, 1.0);
            if live_frac > 0.01 {
                let live_w = (w * live_frac).max(px(8.0));
                let fill_bg = if live_mm >= actuation_mm {
                    linear_gradient(
                        90.0,
                        linear_color_stop(with_alpha(green_ok(), 0.78), 0.0),
                        linear_color_stop(green_ok(), 1.0),
                    )
                } else {
                    linear_gradient(
                        90.0,
                        linear_color_stop(accent_deep(accent), 0.0),
                        linear_color_stop(accent_hover(accent), 1.0),
                    )
                };
                window.paint_quad(quad(
                    Bounds::new(point(ox, oy), size(live_w, h)),
                    Corners::all(px(10.0)),
                    fill_bg,
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            // Actuation marker tick
            let act_frac = (actuation_mm / 3.5).clamp(0.0, 1.0);
            let tick_x = ox + (w * act_frac).clamp(px(3.0), w - px(3.0));
            window.paint_quad(quad(
                Bounds::new(point(tick_x - px(1.2), oy + px(2.0)), size(px(2.4), h - px(4.0))),
                Corners::all(px(2.0)),
                hsla(0.0, 0.0, 1.0, 0.92),
                Edges::all(px(0.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                BorderStyle::Solid,
            ));
        },
    )
    .w_full()
    .h(px(20.0));

    div().w_full().child(bar)
}
