//! Windows 11 Fluent-inspired palette, typography, and spacing tokens for Declutter.
//! Loads crisp native Windows fonts (Segoe UI / Consolas) with bundled fallbacks.

use std::sync::Arc;

use declutter_core::platform::is_system_dark_mode;
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_hover: Color32,
    pub surface_pressed: Color32,
    pub selected: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_subtle: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub danger_hover: Color32,
    pub danger_soft: Color32,
    pub danger_text: Color32,
    pub on_danger: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub track: Color32,
    pub scrim: Color32,
    pub card_shadow: Shadow,
    pub flyout_shadow: Shadow,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark: false,
            bg: Color32::from_rgb(243, 245, 249),
            sidebar: Color32::from_rgb(235, 239, 245),
            surface: Color32::WHITE,
            surface_alt: Color32::from_rgb(248, 250, 252),
            surface_hover: Color32::from_rgb(238, 242, 247),
            surface_pressed: Color32::from_rgb(228, 233, 240),
            selected: Color32::from_rgb(224, 238, 253),
            border: Color32::from_rgb(222, 227, 234),
            border_strong: Color32::from_rgb(176, 184, 196),
            text: Color32::from_rgb(20, 24, 31),
            text_muted: Color32::from_rgb(84, 92, 106),
            text_subtle: Color32::from_rgb(112, 121, 136),
            accent: Color32::from_rgb(0, 99, 177),
            accent_hover: Color32::from_rgb(0, 82, 149),
            accent_soft: Color32::from_rgb(226, 240, 253),
            accent_text: Color32::from_rgb(0, 85, 153),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(196, 43, 28),
            danger_hover: Color32::from_rgb(164, 34, 22),
            danger_soft: Color32::from_rgb(253, 233, 231),
            danger_text: Color32::from_rgb(168, 32, 20),
            on_danger: Color32::WHITE,
            warning: Color32::from_rgb(138, 83, 0),
            warning_soft: Color32::from_rgb(254, 243, 214),
            success: Color32::from_rgb(16, 118, 56),
            success_soft: Color32::from_rgb(222, 245, 230),
            track: Color32::from_rgb(214, 220, 228),
            scrim: Color32::from_black_alpha(96),
            card_shadow: Shadow {
                offset: [0, 2],
                blur: 8,
                spread: 0,
                color: Color32::from_black_alpha(12),
            },
            flyout_shadow: Shadow {
                offset: [0, 10],
                blur: 28,
                spread: 0,
                color: Color32::from_black_alpha(44),
            },
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: Color32::from_rgb(20, 22, 27),
            sidebar: Color32::from_rgb(25, 28, 34),
            surface: Color32::from_rgb(33, 37, 45),
            surface_alt: Color32::from_rgb(28, 32, 39),
            surface_hover: Color32::from_rgb(42, 47, 57),
            surface_pressed: Color32::from_rgb(48, 54, 66),
            selected: Color32::from_rgb(24, 52, 79),
            border: Color32::from_rgb(52, 58, 69),
            border_strong: Color32::from_rgb(84, 92, 108),
            text: Color32::from_rgb(242, 244, 248),
            text_muted: Color32::from_rgb(176, 183, 196),
            text_subtle: Color32::from_rgb(138, 146, 162),
            accent: Color32::from_rgb(88, 196, 255),
            accent_hover: Color32::from_rgb(118, 209, 255),
            accent_soft: Color32::from_rgb(24, 52, 79),
            accent_text: Color32::from_rgb(126, 212, 255),
            on_accent: Color32::from_rgb(11, 20, 30),
            danger: Color32::from_rgb(255, 138, 149),
            danger_hover: Color32::from_rgb(255, 162, 171),
            danger_soft: Color32::from_rgb(66, 30, 35),
            danger_text: Color32::from_rgb(255, 168, 176),
            on_danger: Color32::from_rgb(26, 10, 12),
            warning: Color32::from_rgb(252, 204, 68),
            warning_soft: Color32::from_rgb(62, 48, 18),
            success: Color32::from_rgb(98, 214, 134),
            success_soft: Color32::from_rgb(22, 54, 34),
            track: Color32::from_rgb(58, 65, 78),
            scrim: Color32::from_black_alpha(150),
            card_shadow: Shadow {
                offset: [0, 2],
                blur: 10,
                spread: 0,
                color: Color32::from_black_alpha(64),
            },
            flyout_shadow: Shadow {
                offset: [0, 12],
                blur: 32,
                spread: 0,
                color: Color32::from_black_alpha(120),
            },
        }
    }

    pub fn for_setting(theme: &str) -> Self {
        match theme.to_ascii_lowercase().as_str() {
            "dark" => Self::dark(),
            "light" => Self::light(),
            _ => {
                if is_system_dark_mode().unwrap_or(true) {
                    Self::dark()
                } else {
                    Self::light()
                }
            }
        }
    }
}

/// Loads native Windows Segoe UI fonts so typography feels indistinguishable from a built-in Win11 app.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let prop_candidates = [
        r"C:\Windows\Fonts\seguivf.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];
    for path in prop_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "segoe_ui".to_owned());
            }
            break;
        }
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisb.ttf") {
        fonts
            .font_data
            .insert("segoe_sb".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .insert(FontFamily::Name("semibold".into()), vec!["segoe_sb".to_owned(), "segoe_ui".to_owned()]);
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        fonts
            .font_data
            .insert("consolas".to_owned(), Arc::new(FontData::from_owned(bytes)));
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "consolas".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

pub fn apply_palette(ctx: &egui::Context, p: Palette) {
    let mut style = (*ctx.style()).clone();
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };

    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.faint_bg_color = p.surface_alt;
    v.extreme_bg_color = p.bg;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent_text;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger_text;
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.5_f32, p.accent);
    v.window_corner_radius = CornerRadius::same(12);
    v.window_shadow = p.flyout_shadow;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.popup_shadow = p.flyout_shadow;
    v.menu_corner_radius = CornerRadius::same(8);
    v.striped = false;

    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.noninteractive.weak_bg_fill = p.surface_alt;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = p.surface;
    v.widgets.inactive.weak_bg_fill = p.surface;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.inactive.corner_radius = CornerRadius::same(6);

    v.widgets.hovered.bg_fill = p.surface_hover;
    v.widgets.hovered.weak_bg_fill = p.surface_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.hovered.corner_radius = CornerRadius::same(6);

    v.widgets.active.bg_fill = p.surface_pressed;
    v.widgets.active.weak_bg_fill = p.surface_pressed;
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.active.corner_radius = CornerRadius::same(6);

    v.widgets.open.bg_fill = p.surface_hover;
    v.widgets.open.weak_bg_fill = p.surface_hover;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.open.corner_radius = CornerRadius::same(6);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 7.0;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.foreground_color = false;

    style.text_styles.insert(TextStyle::Heading, FontId::proportional(26.0));
    style.text_styles.insert(TextStyle::Body, FontId::proportional(13.5));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));

    ctx.set_style(style);
}
