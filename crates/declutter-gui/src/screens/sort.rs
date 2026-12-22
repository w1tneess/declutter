use std::collections::BTreeMap;

use declutter_core::fmt::human_size;
use declutter_core::model::{ExportPayload, Move};
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Margin, Rect, Sense, Stroke, Ui};

use crate::app::{ActionKind, DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

enum Row {
    Head { cat: String, count: usize, bytes: u64 },
    Item(Move),
}

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let folder = app.folder.clone();
    let working = app.is_working();

    let visible_moves: Vec<Move> = app
        .results
        .sort
        .as_ref()
        .map(|plan| {
            plan.moves
                .iter()
                .filter(|m| widgets::matches_filter(&app.sort_filter, &[widgets::base_name(&m.src), &m.category]))
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    widgets::screen_header(
        ui,
        p,
        "Sort by type",
        "Moves loose top-level files into folders by type. Shortcuts, config files and recent files stay put.",
        |ui| {
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Export), "Export CSV", !visible_moves.is_empty()).clicked() {
                app.export_csv("sort", ExportPayload::Sort { moves: visible_moves.clone() });
            }
        },
    );

    // Undo banner
    if let Some(ref info) = app.undo.clone() {
        if info.count > 0 {
            egui::Frame::new()
                .fill(p.accent_soft)
                .stroke(Stroke::new(1.0_f32, p.accent.gamma_multiply(0.35)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        icons::paint(ui.painter(), ir, Icon::Undo, p.accent_text);
                        let age = info.age_seconds.map(|s| format!(" ({})", widgets::ago(s))).unwrap_or_default();
                        ui.label(
                            egui::RichText::new(format!(
                                "Last sort moved {} in {}{}.",
                                widgets::plural(info.count as usize, "file"),
                                widgets::base_name(&info.folder),
                                age
                            ))
                            .color(p.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Undo), "Undo last sort", !working).clicked() {
                                app.request_action(
                                    "Undo last sort?",
                                    format!(
                                        "Move {} back to where they were in {}{age}?",
                                        widgets::plural(info.count as usize, "file"),
                                        widgets::base_name(&info.folder),
                                    ),
                                    &format!("Undo {}", widgets::plural(info.count as usize, "file")),
                                    false,
                                    ActionKind::Undo,
                                );
                            }
                        });
                    });
                });
            ui.add_space(10.0);
        }
    }

    // Toolbar
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Rules:").color(p.text_muted));
        let cur_name = app
            .settings
            .active_preset
            .as_deref()
            .and_then(|id| app.presets.iter().find(|pr| pr.id == id))
            .map(|pr| pr.name.clone())
            .unwrap_or_else(|| "Standard (by type)".into());
        egui::ComboBox::from_id_salt("sort_preset")
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                if ui.selectable_value(&mut app.settings.active_preset, None, "Standard (by type)").changed() {
                    app.save_settings(ui.ctx());
                }
                for pr in app.presets.clone() {
                    let label = if pr.builtin { pr.name.clone() } else { format!("{} (yours)", pr.name) };
                    if ui.selectable_value(&mut app.settings.active_preset, Some(pr.id), label).changed() {
                        app.save_settings(ui.ctx());
                    }
                }
            });

        ui.add_space(8.0);
        ui.label(egui::RichText::new("Grace (hrs):").color(p.text_muted));
        let mut hrs = app.settings.recent_hours;
        if ui.add(egui::DragValue::new(&mut hrs).range(0..=72).speed(0.5)).changed() {
            app.settings.recent_hours = hrs;
            app.save_settings(ui.ctx());
        }

        if folder.is_some() {
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Refresh), "Scan again", !working).clicked() {
                app.start_scan(ui.ctx());
            }
        }

        if app.results.sort.is_some() {
            let te = ui.add(
                egui::TextEdit::singleline(&mut app.sort_filter)
                    .hint_text("Filter by name… (Ctrl+F)")
                    .desired_width(200.0),
            );
            if app.focus_filter {
                te.request_focus();
                app.focus_filter = false;
            }
        }
    });

    if let Some(ref plan) = app.results.sort {
        if plan.recent_left > 0 {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!(
                    "Left {} alone because they were touched within the last {} hours. Changes to rules apply on the next scan.",
                    widgets::plural(plan.recent_left as usize, "recent file"),
                    app.settings.recent_hours
                ))
                .size(12.0)
                .color(p.text_subtle),
            );
        }
    }
    ui.add_space(8.0);

    let Some(ref _plan) = app.results.sort else {
        let mut go_home = false;
        let (title, body) = match app.status {
            ScanStatus::Scanning | ScanStatus::Cancelling => ("Looking for files to sort…", "Results appear as soon as this phase finishes."),
            ScanStatus::Cancelled | ScanStatus::Error => ("The scan stopped before sorting.", "Scan again on Home to see these results."),
            _ => ("Scan a folder on Home first.", "Pick a folder and click Scan, then come back here."),
        };
        widgets::empty_state(ui, p, Icon::Sort, title, body, Some(("Go to Home", &mut go_home)));
        if go_home {
            app.page = Page::Home;
        }
        return;
    };

    if app.results.sort.as_ref().is_some_and(|pl| pl.moves.is_empty()) {
        widgets::empty_state(ui, p, Icon::Check, "Nothing to sort. Nice.", "Every loose file is already organized or intentionally left alone.", None);
        return;
    }

    // Group visible moves by category
    let mut grouped: BTreeMap<String, Vec<Move>> = BTreeMap::new();
    for m in &visible_moves {
        grouped.entry(m.category.clone()).or_default().push(m.clone());
    }
    let mut rows = Vec::new();
    for (cat, list) in grouped {
        let bytes: u64 = list.iter().map(|m| m.size).sum();
        rows.push(Row::Head { cat, count: list.len(), bytes });
        for m in list {
            rows.push(Row::Item(m));
        }
    }

    // Action bar height reserved at bottom
    let list_h = (ui.available_height() - 56.0).max(120.0);
    let mut toggle_path: Option<String> = None;
    let mut pin_target: Option<String> = None;
    let mut reveal_target: Option<String> = None;
    let mut detail_target: Option<Move> = None;

    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .show(ui, |ui| {
            ui.set_min_height(list_h);
            ui.set_max_height(list_h);
            if rows.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("No files match your filter.").color(p.text_muted));
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("sort_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, 42.0, rows.len(), |ui, range| {
                        for idx in range {
                            let row = &rows[idx];
                            let w = ui.available_width();
                            let (rect, _) = ui.allocate_exact_size(vec2(w, 42.0), Sense::hover());
                            match row {
                                Row::Head { cat, count, bytes } => {
                                    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface_alt);
                                    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));
                                    ui.painter().text(
                                        pos2(rect.left() + 16.0, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        format!("{}  ·  {}  ·  {}", cat.replace('/', " › "), widgets::plural(*count, "file"), human_size(*bytes as f64)),
                                        FontId::proportional(12.5),
                                        p.text_muted,
                                    );
                                }
                                Row::Item(m) => {
                                    let checked = app.sort_sel.contains(&m.src);
                                    let pin_r = Rect::from_center_size(pos2(rect.right() - 28.0, rect.center().y), vec2(26.0, 26.0));
                                    let row_resp = ui.interact(
                                        Rect::from_min_max(rect.min, pos2(pin_r.left() - 4.0, rect.bottom())),
                                        ui.id().with(("sort_row", &m.src)),
                                        Sense::click(),
                                    );
                                    let pin_resp = ui.interact(pin_r, ui.id().with(("sort_pin", &m.src)), Sense::click())
                                        .on_hover_text("Never touch this file (pin)");
                                    if row_resp.hovered() || pin_resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let bg = if checked {
                                        p.selected
                                    } else if row_resp.hovered() {
                                        p.surface_hover
                                    } else {
                                        p.surface
                                    };
                                    ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
                                    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));

                                    let cb_r = Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y), vec2(18.0, 18.0));
                                    widgets::checkbox_visual(ui.painter(), p, cb_r, checked, false);

                                    let size_txt = human_size(m.size as f64);
                                    ui.painter().text(
                                        pos2(pin_r.left() - 12.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        size_txt,
                                        FontId::proportional(12.5),
                                        p.text_muted,
                                    );
                                    let cat_txt = m.category.replace('/', " › ");
                                    ui.painter().text(
                                        pos2(pin_r.left() - 102.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        cat_txt,
                                        FontId::proportional(12.0),
                                        p.text_subtle,
                                    );
                                    let name_max_x = (pin_r.left() - 250.0).max(rect.left() + 120.0);
                                    let name_rect = Rect::from_min_max(pos2(rect.left() + 48.0, rect.top()), pos2(name_max_x, rect.bottom()));
                                    ui.painter().with_clip_rect(name_rect).text(
                                        pos2(name_rect.left(), rect.center().y),
                                        Align2::LEFT_CENTER,
                                        widgets::base_name(&m.src),
                                        FontId::proportional(13.0),
                                        p.text,
                                    );

                                    if pin_resp.hovered() {
                                        ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
                                    }
                                    icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

                                    if pin_resp.clicked() {
                                        pin_target = Some(m.src.clone());
                                    } else if row_resp.double_clicked() {
                                        reveal_target = Some(m.src.clone());
                                    } else if row_resp.secondary_clicked() {
                                        detail_target = Some(m.clone());
                                    } else if row_resp.clicked() {
                                        toggle_path = Some(m.src.clone());
                                    }
                                }
                            }
                        }
                    });
            }
        });

    if let Some(p_t) = toggle_path {
        if !app.sort_sel.remove(&p_t) {
            app.sort_sel.insert(p_t);
        }
    }
    if let Some(pt) = pin_target {
        app.pin_path(&pt);
    }
    if let Some(rt) = reveal_target {
        app.reveal(&rt);
    }
    if let Some(dt) = detail_target {
        let title = widgets::base_name(&dt.src).to_owned();
        let body = format!("From:\n{}\n\nMoves to:\n{}\n\nSize: {}", dt.src, dt.dst, human_size(dt.size as f64));
        app.show_alert(title, body, Some(dt.src));
    }

    // Bottom action bar — acts ONLY on visible selected rows!
    ui.add_space(10.0);
    let selected_visible: Vec<Move> = visible_moves
        .iter()
        .filter(|m| app.sort_sel.contains(&m.src) && !app.is_pinned_str(&m.src))
        .cloned()
        .collect();
    let sel_bytes: u64 = selected_visible.iter().map(|m| m.size).sum();

    ui.horizontal(|ui| {
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select all", !visible_moves.is_empty()).clicked() {
            for m in &visible_moves {
                if !app.is_pinned_str(&m.src) {
                    app.sort_sel.insert(m.src.clone());
                }
            }
        }
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select none", !app.sort_sel.is_empty()).clicked() {
            for m in &visible_moves {
                app.sort_sel.remove(&m.src);
            }
        }
        ui.label(
            egui::RichText::new(format!(
                "Selected (visible): {}  ·  {}",
                widgets::plural(selected_visible.len(), "file"),
                human_size(sel_bytes as f64)
            ))
            .size(13.0)
            .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let n = selected_visible.len();
            let label = if n == 0 {
                "Sort files".into()
            } else {
                format!("Sort {}", widgets::plural(n, "file"))
            };
            if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Sort), &label, n > 0 && !working).clicked() {
                let hrs = app.settings.recent_hours;
                app.request_action(
                    "Sort files?",
                    format!(
                        "Move {} into type folders inside {}?\n\nNothing is deleted. You can undo this with \"Undo last sort\".",
                        widgets::plural(n, "file"),
                        folder.unwrap_or_default()
                    ),
                    &label,
                    false,
                    ActionKind::Sort {
                        moves: selected_visible,
                        recent_hours: hrs,
                    },
                );
            }
        });
    });
}
