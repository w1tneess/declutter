//! Polished Fluent-inspired reusable UI components for Declutter.

use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Margin, Rect, Response, Sense, Stroke, StrokeKind, Ui};

use crate::icons::{self, Icon};
use crate::theme::{semibold, Palette};

pub fn card_frame(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(20))
        .shadow(p.card_shadow)
}

pub fn subtle_card_frame(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
}

pub fn screen_header(ui: &mut Ui, p: Palette, title: &str, subtitle: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 140.0).max(240.0));
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                egui::RichText::new(title)
                    .font(semibold(27.0))
                    .color(p.text),
            );
            ui.label(egui::RichText::new(subtitle).size(14.0).color(p.text_muted));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
    });
    ui.add_space(16.0);
}

#[derive(Clone, Copy)]
pub enum BtnKind {
    Primary,
    Secondary,
    Subtle,
    Danger,
}

pub fn button(ui: &mut Ui, p: Palette, kind: BtnKind, icon: Option<Icon>, text: &str, enabled: bool) -> Response {
    let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
    let pad_l = if icon.is_some() { 10.0 } else { 14.0 };
    let pad_r = 14.0;
    let font = semibold(13.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), p.text);
    let size = vec2(galley.size().x + icon_w + pad_l + pad_r, 36.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let (fill, border, fg) = match (kind, enabled, resp.hovered(), resp.is_pointer_button_down_on()) {
        (BtnKind::Primary, false, _, _) => (p.track, p.track, p.text_subtle),
        (BtnKind::Primary, true, _, true) => (p.accent_hover, p.accent_hover, p.on_accent),
        (BtnKind::Primary, true, true, false) => (p.accent_hover, p.accent_hover, p.on_accent),
        (BtnKind::Primary, true, false, false) => (p.accent, p.accent, p.on_accent),
        (BtnKind::Danger, false, _, _) => (p.track, p.track, p.text_subtle),
        (BtnKind::Danger, true, true, _) => (p.danger_hover, p.danger_hover, p.on_danger),
        (BtnKind::Danger, true, false, _) => (p.danger, p.danger, p.on_danger),
        (BtnKind::Subtle, false, _, _) => (Color32::TRANSPARENT, Color32::TRANSPARENT, p.text_subtle),
        (BtnKind::Subtle, true, true, _) => (p.surface_hover, Color32::TRANSPARENT, p.accent_text),
        (BtnKind::Subtle, true, false, _) => (Color32::TRANSPARENT, Color32::TRANSPARENT, p.accent_text),
        (BtnKind::Secondary, false, _, _) => (p.surface_alt, p.border, p.text_subtle),
        (BtnKind::Secondary, true, _, true) => (p.surface_pressed, p.accent, p.text),
        (BtnKind::Secondary, true, true, false) => (p.surface_hover, p.border_strong, p.text),
        (BtnKind::Secondary, true, false, false) => (p.surface, p.border_strong, p.text),
    };

    let painter = ui.painter();
    let draw_rect = if enabled && resp.is_pointer_button_down_on() {
        rect.shrink(0.5)
    } else {
        rect
    };
    painter.rect_filled(draw_rect, CornerRadius::same(8), fill);
    if border != Color32::TRANSPARENT {
        painter.rect_stroke(draw_rect, CornerRadius::same(8), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    }

    let mut x = draw_rect.left() + pad_l;
    if let Some(ic) = icon {
        let ir = Rect::from_center_size(pos2(x + 7.5, draw_rect.center().y), vec2(15.0, 15.0));
        icons::paint(painter, ir, ic, fg);
        x += icon_w;
    }
    painter.text(pos2(x, draw_rect.center().y), Align2::LEFT_CENTER, text, font, fg);
    focus_ring(ui, p, &resp);
    resp
}

pub fn keycap(ui: &mut Ui, p: Palette, label: &str) {
    let font = FontId::monospace(10.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), p.text_muted);
    let size = vec2(galley.size().x + 10.0, 19.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), p.surface_alt);
    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0_f32, p.border), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, p.text_muted);
}

pub fn badge(ui: &mut Ui, _p: Palette, text: &str, bg: Color32, fg: Color32) {
    let font = FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), fg);
    let size = vec2(galley.size().x + 12.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
}

pub fn nav_item(
    ui: &mut Ui,
    p: Palette,
    icon: Icon,
    label: &str,
    count: Option<usize>,
    active: bool,
) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 42.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, CornerRadius::same(9), p.selected);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(8), p.surface_hover.gamma_multiply(0.65));
    }

    let fg = if active { p.accent_text } else { p.text_muted };
    let ic_fg = if active { p.accent } else { p.text_subtle };
    let ic_rect = Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), vec2(16.0, 16.0));
    icons::paint(painter, ic_rect, icon, ic_fg);
    painter.text(
        pos2(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if active { semibold(14.0) } else { FontId::proportional(14.0) },
        fg,
    );
    if let Some(n) = count {
        if n > 0 {
            let txt = if n > 9999 { "9999+".into() } else { format_num(n as u64) };
            let font = FontId::monospace(11.0);
            let g = painter.layout_no_wrap(txt.clone(), font.clone(), p.text_muted);
            let pill_w = (g.size().x + 8.0).max(20.0);
            let badge_r = Rect::from_center_size(pos2(rect.right() - 8.0 - pill_w * 0.5, rect.center().y), vec2(pill_w, 20.0));
            painter.rect_filled(
                badge_r,
                CornerRadius::same(4),
                if active { p.surface } else { Color32::TRANSPARENT },
            );
            painter.text(
                badge_r.center(),
                Align2::CENTER_CENTER,
                txt,
                font,
                if active { p.accent_text } else { p.text_subtle },
            );
        }
    }
    focus_ring(ui, p, &resp);
    resp
}

pub fn progress_bar(ui: &mut Ui, p: Palette, fraction: Option<f32>, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), p.track);
    match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0);
            let fill = Rect::from_min_size(rect.min, vec2(rect.width() * f, rect.height()));
            painter.rect_filled(fill, CornerRadius::same(3), p.accent);
        }
        None => {
            let t = ui.ctx().input(|i| i.time) as f32;
            let bar_w = rect.width() * 0.34;
            let span = rect.width() + bar_w;
            let x = rect.left() + ((t * 1.15) % 1.0) * span - bar_w;
            let raw = Rect::from_min_size(pos2(x, rect.top()), vec2(bar_w, rect.height()));
            let clipped = raw.intersect(rect);
            if clipped.width() > 0.5 {
                painter.rect_filled(clipped, CornerRadius::same(3), p.accent);
            }
            ui.ctx().request_repaint();
        }
    }
}

pub fn toggle_switch(ui: &mut Ui, p: Palette, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(42.0, 22.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let anim = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = if *on { p.accent } else { p.surface_alt };
    let border = if *on { p.accent } else { p.border_strong };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    painter.rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    let knob_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), anim);
    let knob_c = if *on { p.on_accent } else { p.text_muted };
    painter.circle_filled(pos2(knob_x, rect.center().y), 7.0, knob_c);
    focus_ring(ui, p, &resp);
    resp
}

pub fn checkbox_visual(painter: &egui::Painter, p: Palette, rect: Rect, checked: bool, disabled: bool) {
    if disabled {
        return;
    }
    if checked {
        painter.rect_filled(rect, CornerRadius::same(5), p.accent);
        icons::paint(painter, rect.shrink(2.0), Icon::Check, p.on_accent);
    } else {
        painter.rect_filled(rect, CornerRadius::same(5), p.surface);
        painter.rect_stroke(rect, CornerRadius::same(5), Stroke::new(1.2_f32, p.border_strong), StrokeKind::Inside);
    }
}

pub fn empty_state(ui: &mut Ui, p: Palette, icon: Icon, title: &str, body: &str, action: Option<(&str, &mut bool)>) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(12), p.surface_alt);
        ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0_f32, p.border), StrokeKind::Inside);
        icons::paint(ui.painter(), rect.shrink(12.0), icon, p.text_muted);
        ui.add_space(12.0);
        ui.label(egui::RichText::new(title).font(semibold(19.0)).color(p.text));
        ui.add_space(4.0);
        ui.label(egui::RichText::new(body).size(13.0).color(p.text_muted));
        if let Some((label, clicked)) = action {
            ui.add_space(16.0);
            if button(ui, p, BtnKind::Primary, None, label, true).clicked() {
                *clicked = true;
            }
        }
    });
}

pub fn format_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn plural(n: usize, word: &str) -> String {
    format!("{} {}", format_num(n as u64), if n == 1 { word.to_owned() } else { format!("{word}s") })
}

pub fn ago(secs: f64) -> String {
    if secs >= 86400.0 {
        let d = (secs / 86400.0).floor() as u64;
        format!("{d} day{} ago", if d == 1 { "" } else { "s" })
    } else if secs >= 3600.0 {
        let h = (secs / 3600.0).floor() as u64;
        format!("{h} hour{} ago", if h == 1 { "" } else { "s" })
    } else if secs >= 60.0 {
        let m = (secs / 60.0).floor() as u64;
        format!("{m} minute{} ago", if m == 1 { "" } else { "s" })
    } else {
        "just now".into()
    }
}

pub fn eta_text(secs: f64) -> String {
    if secs < 60.0 {
        let s = secs.round().max(1.0) as u64;
        format!("About {s} second{} left", if s == 1 { "" } else { "s" })
    } else {
        let m = (secs / 60.0).round().max(1.0) as u64;
        format!("About {m} minute{} left", if m == 1 { "" } else { "s" })
    }
}

pub fn base_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

pub fn rel_path<'a>(path: &'a str, root: Option<&str>) -> &'a str {
    let Some(r) = root else { return path };
    let r = r.trim_end_matches(['\\', '/']);
    if path.eq_ignore_ascii_case(r) {
        return ".";
    }
    if path.len() > r.len() + 1
        && path.is_char_boundary(r.len())
        && path[..r.len()].eq_ignore_ascii_case(r)
        && matches!(path.as_bytes()[r.len()], b'\\' | b'/')
    {
        &path[r.len() + 1..]
    } else {
        path
    }
}

pub fn parent_rel<'a>(path: &'a str, root: Option<&str>) -> &'a str {
    let rel = rel_path(path, root);
    match rel.rfind(['\\', '/']) {
        Some(i) => &rel[..i],
        None => "",
    }
}

pub fn days_old(mtime: f64, now: f64) -> u64 {
    ((now - mtime).max(0.0) / 86400.0).floor() as u64
}

pub fn matches_filter(query: &str, texts: &[&str]) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    let q = q.to_lowercase();
    texts.iter().any(|t| t.to_lowercase().contains(&q))
}

pub fn focus_ring(ui: &Ui, p: Palette, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect.expand(2.0), 10.0, Stroke::new(2.0_f32, p.accent), StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_reports_a_change_only_on_click() {
        let ctx = egui::Context::default();
        let mut on = false;
        let mut pos = egui::Pos2::ZERO;
        for pressed in [None, Some(true), Some(false), None] {
            let mut input = egui::RawInput::default();
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerMoved(pos));
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let response = toggle_switch(ui, Palette::light(), &mut on);
                    pos = response.rect.center();
                    assert_eq!(response.changed(), pressed == Some(false));
                });
            });
        }
        assert!(on);
    }
}
