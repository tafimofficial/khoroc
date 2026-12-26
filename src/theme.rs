use crate::model::ThemeMode;
use egui::{Color32, FontData, FontDefinitions, FontFamily, Visuals};
use std::sync::Arc;

pub use crate::text_bn::{draw_text, draw_text_clipped, measure_width, Weight};

/// Ultra-clean, calm, flat, razor-fast palette (zero heavy shadows/blur/glow overhead = locked 60fps!).
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_sub: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_fg: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub scrim: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg: Color32::from_rgb(12, 15, 19),
            card: Color32::from_rgb(20, 25, 31),
            card_alt: Color32::from_rgb(29, 36, 44),
            border: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            text: Color32::from_rgb(243, 245, 248),
            text_sub: Color32::from_rgb(156, 168, 182),
            text_muted: Color32::from_rgb(104, 117, 132),
            accent: Color32::from_rgb(52, 211, 153),
            accent_soft: Color32::from_rgba_unmultiplied(52, 211, 153, 34),
            accent_fg: Color32::from_rgb(10, 18, 14),
            danger: Color32::from_rgb(251, 113, 133),
            danger_soft: Color32::from_rgba_unmultiplied(251, 113, 133, 34),
            scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 155),
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg: Color32::from_rgb(245, 246, 248),
            card: Color32::from_rgb(255, 255, 255),
            card_alt: Color32::from_rgb(236, 239, 243),
            border: Color32::from_rgba_unmultiplied(15, 23, 42, 16),
            text: Color32::from_rgb(17, 24, 39),
            text_sub: Color32::from_rgb(90, 102, 118),
            text_muted: Color32::from_rgb(140, 150, 164),
            accent: Color32::from_rgb(13, 148, 108),
            accent_soft: Color32::from_rgba_unmultiplied(13, 148, 108, 28),
            accent_fg: Color32::WHITE,
            danger: Color32::from_rgb(225, 58, 90),
            danger_soft: Color32::from_rgba_unmultiplied(225, 58, 90, 26),
            scrim: Color32::from_rgba_unmultiplied(15, 23, 42, 120),
        }
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    defs.font_data.insert("hind_reg".into(), Arc::new(FontData::from_static(crate::text_bn::FONT_REG)));
    defs.families.entry(FontFamily::Proportional).or_default().insert(0, "hind_reg".into());
    ctx.set_fonts(defs);

    let mut style = (*ctx.style()).clone();
    style.interaction.selectable_labels = false;
    style.interaction.multi_widget_text_select = false;
    let mut v = Visuals::dark();
    v.panel_fill = Palette::dark().bg;
    style.visuals = v;
    ctx.set_style(style);
}
