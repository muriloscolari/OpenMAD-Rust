//! Refined dark design tokens (Hallmark-disciplined surface ladder, Inter typography, Lucide icons, and restrained dynamic accent).

use gpui::{
    App, BoxShadow, Hsla, Rgba, SharedString, hsla, point, px, rgba,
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
    pub const HEADING: f32 = 14.5;
    pub const BODY: f32 = 13.0;
    pub const CAPTION: f32 = 11.5;
}

// Concentric radii (outer = inner + padding)
pub const R_SM: f32 = 7.0;
pub const R_MD: f32 = 10.0;
pub const R_LG: f32 = 13.0;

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

// Dark surface ladder (+2.5–3% lightness per step, subtle slate-cool chroma, never pure #000/#fff)
pub fn bg_base() -> Hsla {
    rgb8(13, 14, 18) // #0D0E12 — canvas paper
}
pub fn bg_sidebar() -> Hsla {
    rgb8(16, 18, 23) // #101217 — persistent chrome
}
pub fn bg_header() -> Hsla {
    rgb8(15, 17, 22) // #0F1116 — top bar
}
pub fn bg_surface() -> Hsla {
    rgb8(21, 23, 30) // #15171E — card surface (lighter than canvas)
}
pub fn bg_well() -> Hsla {
    rgb8(27, 30, 39) // #1B1E27 — tinted well inside cards (no double border)
}
pub fn bg_elevated() -> Hsla {
    rgb8(31, 34, 44) // #1F222C — interactive control / popover surface
}
pub fn bg_hover() -> Hsla {
    rgb8(40, 44, 56) // #282C38 — hover step
}
pub fn bg_active() -> Hsla {
    rgb8(25, 28, 36) // #191C24 — active/pressed step
}
pub fn bg_segment() -> Hsla {
    rgb8(15, 17, 22) // #0F1116 — recessed segmented track
}
pub fn bg_input() -> Hsla {
    rgb8(14, 15, 20) // #0E0F14 — text field interior
}

// Hairline rules that survive cleanly on dark paper & cards
pub fn border_subtle() -> Hsla {
    rgba8(232, 236, 248, 0.08)
}
pub fn border_card() -> Hsla {
    rgba8(232, 236, 248, 0.095)
}
pub fn border_field() -> Hsla {
    rgba8(232, 236, 248, 0.14)
}
pub fn border_strong() -> Hsla {
    rgba8(232, 236, 248, 0.22)
}

// Soft off-white ink hierarchy (never harsh #FFFFFF for running body text)
pub fn text_primary() -> Hsla {
    rgb8(236, 238, 244) // #ECEEF4
}
pub fn text_secondary() -> Hsla {
    rgb8(164, 169, 184) // #A4A9B8
}
pub fn text_muted() -> Hsla {
    rgb8(116, 121, 138) // #74798A
}

pub fn accent_blue() -> Hsla {
    rgb8(42, 138, 246) // restrained high-legibility blue
}
pub fn green_ok() -> Hsla {
    rgb8(54, 198, 102)
}
pub fn amber_warn() -> Hsla {
    rgb8(242, 162, 34)
}
pub fn red_danger() -> Hsla {
    rgb8(239, 83, 80)
}
pub fn cyan_rt() -> Hsla {
    rgb8(96, 198, 240)
}

/// Derives a calm, readable dark-mode UI accent color from the keyboard's active RGB color.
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
        return accent_blue();
    }

    // Lift very dark keyboard colors and gently tame overly harsh neon chroma on dark UI
    let boost = if lum < 0.32 {
        (0.46 / lum.max(0.08)).min(2.1)
    } else {
        1.0
    };
    let lifted: Hsla = Rgba {
        r: (r * boost).clamp(0.14, 0.96),
        g: (g * boost).clamp(0.14, 0.96),
        b: (b * boost).clamp(0.14, 0.96),
        a: 1.0,
    }
    .into();
    Hsla {
        s: (lifted.s * 0.86).clamp(0.25, 0.82),
        l: lifted.l.clamp(0.44, 0.64),
        ..lifted
    }
}

pub fn accent_hover(c: Hsla) -> Hsla {
    Hsla {
        l: (c.l + 0.06).min(0.76),
        ..c
    }
}

pub fn accent_pressed(c: Hsla) -> Hsla {
    Hsla {
        l: (c.l - 0.06).max(0.26),
        ..c
    }
}

pub fn accent_deep(c: Hsla) -> Hsla {
    Hsla {
        l: (c.l - 0.10).max(0.22),
        ..c
    }
}

/// Returns dark or near-white ink for >= 4.5:1 contrast on a filled accent control.
pub fn contrast_on(c: Hsla) -> Hsla {
    let r: Rgba = c.into();
    let lum = 0.2126 * r.r + 0.7152 * r.g + 0.0722 * r.b;
    if lum > 0.50 {
        rgb8(14, 16, 21)
    } else {
        hsla(0.0, 0.0, 0.98, 1.0)
    }
}

/// Floating shadow reserved strictly for true overlays (popovers, modals, toasts).
pub fn popover_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: rgba(0x0000008c).into(),
            offset: point(px(0.0), px(12.0)),
            blur_radius: px(30.0),
            spread_radius: px(0.0),
            inset: false,
        },
        BoxShadow {
            color: rgba(0x00000044).into(),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(6.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
}
