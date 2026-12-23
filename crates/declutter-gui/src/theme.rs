//! Calm Ink-tinted neutral palette, native Windows typography, and 4px spacing tokens for Declutter.
//! Loads native Windows fonts (Segoe UI / Consolas) with bundled fallbacks.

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
    pub track: Color32,
    pub scrim: Color32,
    pub card_shadow: Shadow,
    pub flyout_shadow: Shadow,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark: false,
            bg: Color32::from_rgb(244, 246, 249),          // #f4f6f9
            sidebar: Color32::from_rgb(236, 240, 245),     // #ecf0f5
            surface: Color32::WHITE,                       // #ffffff
            surface_alt: Color32::from_rgb(237, 241, 246), // #edf1f6
            surface_hover: Color32::from_rgb(230, 236, 243),
            surface_pressed: Color32::from_rgb(220, 227, 237),
            selected: Color32::from_rgb(228, 240, 252),    // #e4f0fc
            border: Color32::from_rgb(221, 226, 234),      // #dde2ea
            border_strong: Color32::from_rgb(138, 148, 166), // #8a94a6 (3.06:1 on #fff)
            text: Color32::from_rgb(18, 23, 32),           // #121720 (17.96:1 on #fff)
            text_muted: Color32::from_rgb(76, 86, 104),    // #4c5668 (7.40:1 on #fff)
            text_subtle: Color32::from_rgb(95, 106, 125),  // #5f6a7d (5.05:1 on #f4f6f9)
            accent: Color32::from_rgb(0, 99, 177),         // #0063b1 (6.14:1 w/ #fff)
            accent_hover: Color32::from_rgb(0, 78, 140),   // #004e8c
            accent_soft: Color32::from_rgb(228, 240, 252), // #e4f0fc
            accent_text: Color32::from_rgb(0, 86, 154),    // #00569a (6.93:1 on #f4f6f9)
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(196, 43, 28),        // #c42b1c (5.66:1 w/ #fff)
            danger_hover: Color32::from_rgb(164, 34, 22),
            danger_soft: Color32::from_rgb(252, 235, 233),
            danger_text: Color32::from_rgb(168, 32, 20),
            on_danger: Color32::WHITE,
            warning: Color32::from_rgb(138, 83, 0),        // #8a5300 (5.77:1 on #fdf4da)
            warning_soft: Color32::from_rgb(253, 244, 218), // #fdf4da
            success: Color32::from_rgb(22, 121, 63),
            track: Color32::from_rgb(214, 220, 230),
            scrim: Color32::from_black_alpha(96),
            card_shadow: Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_black_alpha(12),
            },
            flyout_shadow: Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_black_alpha(36),
            },
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: Color32::from_rgb(11, 14, 20),             // #0b0e14
            sidebar: Color32::from_rgb(16, 20, 28),        // #10141c
            surface: Color32::from_rgb(20, 25, 34),        // #141922
            surface_alt: Color32::from_rgb(27, 34, 48),    // #1b2230
            surface_hover: Color32::from_rgb(33, 41, 56),
            surface_pressed: Color32::from_rgb(40, 49, 67),
            selected: Color32::from_rgb(19, 40, 64),       // #132840
            border: Color32::from_rgb(39, 48, 65),         // #273041
            border_strong: Color32::from_rgb(93, 105, 126), // #5d697e (3.18:1 on #141922)
            text: Color32::from_rgb(238, 241, 246),        // #eef1f6 (17.06:1 on #0b0e14)
            text_muted: Color32::from_rgb(165, 175, 191),  // #a5afbf (8.72:1 on #0b0e14)
            text_subtle: Color32::from_rgb(133, 145, 165), // #8591a5 (5.53:1 on #141922)
            accent: Color32::from_rgb(88, 168, 255),       // #58a8ff (7.59:1 w/ #061220)
            accent_hover: Color32::from_rgb(116, 184, 255), // #74b8ff
            accent_soft: Color32::from_rgb(19, 40, 64),    // #132840
            accent_text: Color32::from_rgb(126, 192, 255), // #7ec0ff (10.00:1 on #0b0e14)
            on_accent: Color32::from_rgb(6, 18, 32),       // #061220
            danger: Color32::from_rgb(240, 113, 120),      // #f07178 (6.60:1 w/ #1f0b0d)
            danger_hover: Color32::from_rgb(245, 136, 142),
            danger_soft: Color32::from_rgb(56, 26, 30),
            danger_text: Color32::from_rgb(255, 160, 165),
            on_danger: Color32::from_rgb(31, 11, 13),      // #1f0b0d
            warning: Color32::from_rgb(242, 193, 78),      // #f2c14e (9.01:1 on #2e2511)
            warning_soft: Color32::from_rgb(46, 37, 17),   // #2e2511
            success: Color32::from_rgb(76, 195, 138),
            track: Color32::from_rgb(44, 52, 66),
            scrim: Color32::from_black_alpha(152),
            card_shadow: Shadow::NONE,
            flyout_shadow: Shadow {
                offset: [0, 10],
                blur: 28,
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
    v.window_corner_radius = CornerRadius::same(16);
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
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = p.surface_hover;
    v.widgets.hovered.weak_bg_fill = p.surface_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = p.surface_pressed;
    v.widgets.active.weak_bg_fill = p.surface_pressed;
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v.widgets.open.bg_fill = p.surface_hover;
    v.widgets.open.weak_bg_fill = p.surface_hover;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.open.corner_radius = CornerRadius::same(8);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.foreground_color = false;

    style.text_styles.insert(TextStyle::Heading, FontId::proportional(24.0));
    style.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));

    ctx.set_style(style);
}
