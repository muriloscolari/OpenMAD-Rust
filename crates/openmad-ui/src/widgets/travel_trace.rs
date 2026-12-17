//! Live oscilloscope travel trace canvas (0.00 - 3.50 mm over time) rendered natively on GPU.

use crate::theme::{bg_base, border_subtle, font_inter, green_ok, text_muted, with_alpha};
use gpui::{
    BorderStyle, Bounds, Corners, Edges, Font, Hsla, ParentElement, PathBuilder, SharedString,
    Styled, TextAlign, TextRun, canvas, div, hsla, point, px, quad, size,
};

pub fn render_travel_trace(
    samples: Vec<f32>,
    actuation_mm: f32,
    dead_top_mm: f32,
    dead_bot_mm: f32,
    accent: Hsla,
    waiting_label: &'static str,
) -> gpui::Div {
    let trace = canvas(
        move |_bounds, _window, _cx| {},
        move |bounds, _, window, cx| {
            let ox = bounds.origin.x;
            let oy = bounds.origin.y;
            let bw = bounds.size.width;
            let bh = bounds.size.height;

            // Container background
            window.paint_quad(quad(
                bounds,
                Corners::all(px(12.0)),
                bg_base(),
                Edges::all(px(1.0)),
                border_subtle(),
                BorderStyle::Solid,
            ));

            let pad_x = 10.0_f32;
            let pad_y = 8.0_f32;
            let w = (f32::from(bw) - pad_x * 2.0).max(20.0);
            let h = (f32::from(bh) - pad_y * 2.0).max(16.0);
            let y_for_mm = |mm: f32| -> f32 {
                let frac = (mm / 3.5).clamp(0.0, 1.0);
                f32::from(oy) + pad_y + frac * h
            };

            // Top & bottom dead-band shading
            if dead_top_mm > 0.01 {
                let top_h = (y_for_mm(dead_top_mm) - (f32::from(oy) + pad_y)).max(2.0);
                window.paint_quad(quad(
                    Bounds::new(point(ox + px(pad_x), oy + px(pad_y)), size(px(w), px(top_h))),
                    Corners::all(px(4.0)),
                    hsla(0.0, 0.0, 1.0, 0.035),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }
            if dead_bot_mm > 0.01 {
                let bot_y = y_for_mm((3.5 - dead_bot_mm).max(0.0));
                let bot_h = ((f32::from(oy) + pad_y + h) - bot_y).max(2.0);
                window.paint_quad(quad(
                    Bounds::new(point(ox + px(pad_x), px(bot_y)), size(px(w), px(bot_h))),
                    Corners::all(px(4.0)),
                    hsla(0.0, 0.0, 1.0, 0.035),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
            }

            let label_font = Font {
                family: font_inter(),
                ..Default::default()
            };

            // Horizontal grid lines at 1mm, 2mm, 3mm
            for mm in [1.0_f32, 2.0, 3.0] {
                let gy = y_for_mm(mm);
                window.paint_quad(quad(
                    Bounds::new(point(ox + px(pad_x), px(gy)), size(px(w), px(1.0))),
                    Corners::all(px(0.0)),
                    hsla(0.0, 0.0, 1.0, 0.055),
                    Edges::all(px(0.0)),
                    hsla(0.0, 0.0, 0.0, 0.0),
                    BorderStyle::Solid,
                ));
                let txt = SharedString::from(format!("{mm:.0}mm"));
                let run = TextRun {
                    len: txt.len(),
                    font: label_font.clone(),
                    color: with_alpha(text_muted(), 0.72),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(txt, px(9.5), &[run], None);
                let _ = shaped.paint(
                    point(ox + px(pad_x + 4.0), px(gy - 12.0)),
                    px(11.0),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }

            // Actuation threshold line + right-aligned label
            let act_y = y_for_mm(actuation_mm);
            window.paint_quad(quad(
                Bounds::new(point(ox + px(pad_x), px(act_y)), size(px(w), px(1.5))),
                Corners::all(px(0.0)),
                with_alpha(green_ok(), 0.80),
                Edges::all(px(0.0)),
                hsla(0.0, 0.0, 0.0, 0.0),
                BorderStyle::Solid,
            ));
            let act_txt = SharedString::from(format!("{:.2}mm", actuation_mm));
            let act_run = TextRun {
                len: act_txt.len(),
                font: label_font.clone(),
                color: with_alpha(green_ok(), 0.92),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let act_shaped = window
                .text_system()
                .shape_line(act_txt, px(9.5), &[act_run], None);
            let _ = act_shaped.paint(
                point(
                    ox + px(pad_x + w) - act_shaped.width - px(4.0),
                    px((act_y - 12.5).max(f32::from(oy) + 4.0)),
                ),
                px(11.0),
                TextAlign::Left,
                None,
                window,
                cx,
            );

            // Waveform trace + translucent fill
            let n = samples.len();
            if n >= 2 {
                let step_x = w / ((n - 1).max(1) as f32);
                let mut area = PathBuilder::fill();
                area.move_to(point(ox + px(pad_x), oy + px(pad_y)));
                for (i, &mm) in samples.iter().enumerate() {
                    area.line_to(point(ox + px(pad_x + i as f32 * step_x), px(y_for_mm(mm))));
                }
                area.line_to(point(
                    ox + px(pad_x + (n - 1) as f32 * step_x),
                    oy + px(pad_y),
                ));
                area.close();
                if let Ok(path) = area.build() {
                    window.paint_path(path, with_alpha(accent, 0.18));
                }

                let mut line = PathBuilder::stroke(px(2.0));
                for (i, &mm) in samples.iter().enumerate() {
                    let pt = point(ox + px(pad_x + i as f32 * step_x), px(y_for_mm(mm)));
                    if i == 0 {
                        line.move_to(pt);
                    } else {
                        line.line_to(pt);
                    }
                }
                if let Ok(path) = line.build() {
                    window.paint_path(path, accent);
                }
            } else {
                let txt = SharedString::from(waiting_label);
                let run = TextRun {
                    len: txt.len(),
                    font: label_font,
                    color: with_alpha(text_muted(), 0.75),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(txt, px(11.5), &[run], None);
                let _ = shaped.paint(
                    point(
                        ox + (bw - shaped.width) * 0.5,
                        oy + (bh - px(14.0)) * 0.5,
                    ),
                    px(14.0),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        },
    )
    .w_full()
    .h(px(102.0));

    div().w_full().child(trace)
}
