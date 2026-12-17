//! Obsidian Studio dark design system, Inter typography, Lucide icon font, and dynamic keyboard accent.

use gpui::{
    App, BoxShadow, Hsla, Pixels, Rgba, SharedString, hsla, linear_color_stop, linear_gradient,
    point, px, rgba,
};
use std::borrow::Cow;

pub const INTER_REGULAR_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");
pub const INTER_MEDIUM_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Inter-Medium.ttf");
pub const INTER_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf");
pub const LUCIDE_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/lucide.ttf");

pub const FONT_INTER: &str = "Inter";
pub const FONT_LUCIDE: &str = "lucide";

pub fn register_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(INTER_REGULAR_BYTES),
        Cow::Borrowed(INTER_MEDIUM_BYTES),
        Cow::Borrowed(INTER_SEMIBOLD_BYTES),
        Cow::Borrowed(LUCIDE_FONT_BYTES),
    ];
    let _ = cx.text_system().add_fonts(fonts);
}

pub fn font_inter() -> SharedString {
    SharedString::from(FONT_INTER)
}

pub fn font_lucide() -> SharedString {
    SharedString::from(FONT_LUCIDE)
}

pub mod type_scale {
    pub const DISPLAY: f32 = 30.0;
    pub const TITLE: f32 = 18.0;
    pub const HEADING: f32 = 14.0;
    pub const BODY: f32 = 13.0;
    pub const CAPTION: f32 = 11.5;
}

pub const R_SM: f32 = 7.0;
pub const R_MD: f32 = 10.0;
pub const R_LG: f32 = 14.0;

#[inline]
pub fn rgb8(r: u8, g: u8, b: u8) -> Hsla {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

#[inline]
pub fn rgba8(r: u8, g: u8, b: u8, a: f32) -> Hsla {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a.clamp(0.0, 1.0),
    }
    .into()
}

#[inline]
pub fn with_alpha(c: Hsla, a: f32) -> Hsla {
    Hsla {
        a: a.clamp(0.0, 1.0),
        ..c
    }
}

#[inline]
pub fn mix_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let ra: Rgba = a.into();
    let rb: Rgba = b.into();
    Rgba {
        r: ra.r + (rb.r - ra.r) * t,
        g: ra.g + (rb.g - ra.g) * t,
        b: ra.b + (rb.b - ra.b) * t,
        a: ra.a + (rb.a - ra.a) * t,
    }
    .into()
}

// Refined Obsidian Studio palette
pub fn bg_base() -> Hsla {
    rgb8(9, 10, 14) // #090A0E
}
pub fn bg_sidebar() -> Hsla {
    rgb8(13, 14, 20) // #0D0E14
}
pub fn bg_header() -> Hsla {
    rgb8(11, 12, 18) // #0B0C12
}
pub fn bg_surface() -> Hsla {
    rgb8(19, 20, 28) // #13141C
}
pub fn bg_surface_top() -> Hsla {
    rgb8(23, 25, 34) // #171922
}
pub fn bg_elevated() -> Hsla {
    rgb8(27, 29, 39) // #1B1D27
}
pub fn bg_hover() -> Hsla {
    rgb8(36, 39, 52) // #242734
}
pub fn bg_segment() -> Hsla {
    rgb8(13, 14, 20) // #0D0E14
}
pub fn bg_input() -> Hsla {
    rgb8(11, 12, 17) // #0B0C11
}

pub fn border_subtle() -> Hsla {
    rgba8(255, 255, 255, 0.07)
}
pub fn border_glass_top() -> Hsla {
    rgba8(255, 255, 255, 0.12)
}
pub fn border_strong() -> Hsla {
    rgba8(255, 255, 255, 0.18)
}

pub fn text_primary() -> Hsla {
    rgb8(244, 245, 249) // #F4F5F9
}
pub fn text_secondary() -> Hsla {
    rgb8(168, 172, 186) // #A8ACBA
}
pub fn text_muted() -> Hsla {
    rgb8(112, 116, 134) // #707486
}

pub fn accent_blue() -> Hsla {
    rgb8(10, 132, 255) // #0A84FF
}
pub fn green_ok() -> Hsla {
    rgb8(48, 209, 88) // #30D158
}
pub fn amber_warn() -> Hsla {
    rgb8(255, 159, 10) // #FF9F0A
}
pub fn red_danger() -> Hsla {
    rgb8(255, 69, 58) // #FF453A
}
pub fn cyan_rt() -> Hsla {
    rgb8(100, 210, 255) // #64D2FF
}

/// Derives a crisp dark-mode UI accent color from the keyboard's active RGB color.
pub fn dynamic_accent(rgb: [u8; 3]) -> Hsla {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;

    if max < 0.08 {
        return accent_blue();
    }

    if max - min < 0.08 && lum > 0.75 {
        return Rgba {
            r: 0.36,
            g: 0.68,
            b: 1.0,
            a: 1.0,
        }
        .into();
    }

    let boost = if lum < 0.30 {
        (0.42 / lum.max(0.08)).min(2.2)
    } else {
        1.0
    };
    Rgba {
        r: (r * boost).clamp(0.14, 1.0),
        g: (g * boost).clamp(0.14, 1.0),
        b: (b * boost).clamp(0.14, 1.0),
        a: 1.0,
    }
    .into()
}

pub fn accent_hover(c: Hsla) -> Hsla {
    let r: Rgba = c.into();
    Rgba {
        r: (r.r + (1.0 - r.r) * 0.16).min(1.0),
        g: (r.g + (1.0 - r.g) * 0.16).min(1.0),
        b: (r.b + (1.0 - r.b) * 0.16).min(1.0),
        a: r.a,
    }
    .into()
}

pub fn accent_deep(c: Hsla) -> Hsla {
    let r: Rgba = c.into();
    Rgba {
        r: (r.r * 0.78).clamp(0.0, 1.0),
        g: (r.g * 0.78).clamp(0.0, 1.0),
        b: (r.b * 0.78).clamp(0.0, 1.0),
        a: r.a,
    }
    .into()
}

/// Returns dark or white text for maximum legibility on a solid accent button.
pub fn contrast_on(c: Hsla) -> Hsla {
    let r: Rgba = c.into();
    let lum = 0.2126 * r.r + 0.7152 * r.g + 0.0722 * r.b;
    if lum > 0.60 {
        rgb8(14, 15, 20)
    } else {
        hsla(0.0, 0.0, 1.0, 1.0)
    }
}

pub fn card_background() -> gpui::Background {
    linear_gradient(
        180.0,
        linear_color_stop(bg_surface_top(), 0.0),
        linear_color_stop(bg_surface(), 1.0),
    )
}

pub fn primary_button_bg(accent: Hsla) -> gpui::Background {
    linear_gradient(
        180.0,
        linear_color_stop(accent_hover(accent), 0.0),
        linear_color_stop(accent, 1.0),
    )
}

pub fn card_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: rgba(0x00000048).into(),
        offset: point(px(0.0), px(8.0)),
        blur_radius: px(24.0),
        spread_radius: px(-2.0),
        inset: false,
    }]
}

pub fn popover_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: rgba(0x00000099).into(),
            offset: point(px(0.0), px(14.0)),
            blur_radius: px(36.0),
            spread_radius: px(0.0),
            inset: false,
        },
        BoxShadow {
            color: rgba(0x00000055).into(),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(8.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
}

pub fn glow_shadow(accent: Hsla, blur: Pixels) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: with_alpha(accent, 0.28),
        offset: point(px(0.0), px(4.0)),
        blur_radius: blur,
        spread_radius: px(-1.0),
        inset: false,
    }]
}
