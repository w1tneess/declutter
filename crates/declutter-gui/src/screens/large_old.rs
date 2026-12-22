use std::collections::HashSet;

use declutter_core::fmt::human_size;
use declutter_core::model::{ExportPayload, FileRef, Leftover, SizeEntry};
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Rect, Sense, Stroke, Ui};

use crate::app::{ActionKind, DeclutterApp, LargeOldView, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

enum Row {
    Head { text: String, warning: bool },
    Left(Leftover),
    File(FileRef),
}

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let working = app.is_working();
    let folder = app.folder.clone();
    let now = app.now_unix();

    let shown_left: Vec<Leftover> = app
        .results
        .leftovers
        .as_ref()
        .map(|xs| {
            xs.iter()
                .filter(|x| widgets::matches_filter(&app.large_filter, &[widgets::base_name(&x.path), &x.reason]))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let left_set: HashSet<String> = app
        .results
        .leftovers
        .as_ref()
        .map(|xs| xs.iter().map(|x| x.path.to_lowercase()).collect())
        .unwrap_or_default();
    let shown_large: Vec<FileRef> = app
        .results
        .large_old
        .as_ref()
        .map(|fs| {
            fs.iter()
                .filter(|f| {
                    !left_set.contains(&f.path.to_lowercase())
                        && widgets::matches_filter(&app.large_filter, &[widgets::base_name(&f.path)])
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    widgets::screen_header(
        ui,
        p,
        "Large & old files",
        "Big or long-untouched files plus likely leftovers. Nothing is preselected",
        |ui| {
            let can_export = !shown_large.is_empty() || !shown_left.is_empty();
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Export), "Export CSV", can_export).clicked() {
                if !shown_large.is_empty() {
                    app.export_csv("large-old", ExportPayload::LargeOld { files: shown_large.clone() });
                } else {
                    app.export_csv("leftovers", ExportPayload::Leftovers { items: shown_left.clone() });
                }
            }
            if !shown_large.is_empty()
                && !shown_left.is_empty()
                && widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Export), "Leftovers CSV", true).clicked()
            {
                app.export_csv("leftovers", ExportPayload::Leftovers { items: shown_left.clone() });
            }
        },
    );

    // Toolbar: decimal min MB, older days, Scan again, segmented Files/Space view
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Bigger than (MB):").color(p.text_muted));
        let mut mb = app.settings.min_mb;
        if ui.add(egui::DragValue::new(&mut mb).range(0.0..=1_048_576.0).speed(1.0)).changed() {
            app.settings.min_mb = mb;
            app.save_settings(ui.ctx());
        }
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Older than (days):").color(p.text_muted));
        let mut days = app.settings.older_days;
        if ui.add(egui::DragValue::new(&mut days).range(0..=36_500).speed(1.0)).changed() {
            app.settings.older_days = days;
            app.save_settings(ui.ctx());
        }
        if folder.is_some()
            && widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Refresh), "Scan again", !working).clicked()
        {
            app.start_scan(ui.ctx());
        }
        if app.results.breakdown.is_some() {
            ui.add_space(8.0);
            if widgets::button(
                ui,
                p,
                if app.large_view == LargeOldView::Files { BtnKind::Primary } else { BtnKind::Secondary },
                None,
                "Files",
                true,
            )
            .clicked()
            {
                app.large_view = LargeOldView::Files;
            }
            if widgets::button(
                ui,
                p,
                if app.large_view == LargeOldView::Space { BtnKind::Primary } else { BtnKind::Secondary },
                None,
                "Where the space goes",
                true,
            )
            .clicked()
            {
                app.large_view = LargeOldView::Space;
            }
        }
    });
    ui.label(egui::RichText::new("0 turns a filter off. Both filters must match. Filter changes apply on the next scan.").size(11.5).color(p.text_subtle));
    ui.add_space(8.0);

    // Space breakdown bar charts
    if app.large_view == LargeOldView::Space {
        if let Some(ref breakdown) = app.results.breakdown {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Note: sizes reflect scanned files only (hidden, very recent, online-only, project and portable-app folders are excluded for safety).")
                        .size(12.0)
                        .color(p.text_subtle),
                );
                ui.add_space(10.0);
                let cols = if ui.available_width() > 740.0 { 2 } else { 1 };
                let col_w = (ui.available_width() - if cols == 2 { 16.0 } else { 0.0 }) / cols as f32;
                let show_bars = |ui: &mut Ui, title: &str, entries: &[SizeEntry], is_folder: bool| {
                    widgets::card_frame(p).show(ui, |ui| {
                        ui.set_width((col_w - 36.0).max(200.0));
                        ui.label(egui::RichText::new(title).size(15.0).strong().color(p.text));
                        ui.add_space(10.0);
                        let max_b = entries.iter().map(|e| e.bytes).max().unwrap_or(1).max(1) as f32;
                        for (i, entry) in entries.iter().take(10).enumerate() {
                            let label = if is_folder {
                                widgets::rel_path(&entry.name, folder.as_deref())
                            } else {
                                &entry.name
                            };
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(label).size(13.0).color(if i == 0 { p.text } else { p.text_muted }));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{} · {}", human_size(entry.bytes as f64), widgets::plural(entry.files as usize, "file")))
                                            .monospace()
                                            .size(11.5)
                                            .color(p.text_muted),
                                    );
                                });
                            });
                            let (bar_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                            ui.painter().rect_filled(bar_r, CornerRadius::same(3), p.track);
                            let frac = (entry.bytes as f32 / max_b).clamp(0.01, 1.0);
                            let fill = Rect::from_min_size(bar_r.min, vec2(bar_r.width() * frac, bar_r.height()));
                            let bar_c = if i == 0 { p.accent } else { p.border_strong };
                            ui.painter().rect_filled(fill, CornerRadius::same(3), bar_c);
                            ui.add_space(8.0);
                        }
                    });
                };
                if cols == 2 {
                    ui.horizontal_top(|ui| {
                        show_bars(ui, "Biggest folders", &breakdown.folders, true);
                        ui.add_space(16.0);
                        show_bars(ui, "By file type", &breakdown.types, false);
                    });
                } else {
                    show_bars(ui, "Biggest folders", &breakdown.folders, true);
                    ui.add_space(14.0);
                    show_bars(ui, "By file type", &breakdown.types, false);
                }
            });
            return;
        }
    }

    if app.results.large_old.is_none() || app.results.leftovers.is_none() {
        let mut go_home = false;
        let (title, body) = match app.status {
            ScanStatus::Scanning | ScanStatus::Cancelling => ("Looking for large and old files…", "Results appear as soon as this phase finishes."),
            ScanStatus::Cancelled | ScanStatus::Error => ("The scan stopped before this check.", "Scan again on Home to see these results."),
            _ => ("Scan a folder on Home first.", "Pick a folder and click Scan, then come back here."),
        };
        widgets::empty_state(ui, p, Icon::Storage, title, body, Some(("Go to Home", &mut go_home)));
        if go_home {
            app.page = Page::Home;
        }
        return;
    }

    if app.results.large_old.as_ref().is_some_and(Vec::is_empty)
        && app.results.leftovers.as_ref().is_some_and(Vec::is_empty)
    {
        widgets::empty_state(ui, p, Icon::Check, "Nothing matches", "Lower the size or age filter if you expected more", None);
        return;
    }

    ui.horizontal(|ui| {
        let te = ui.add(
            egui::TextEdit::singleline(&mut app.large_filter)
                .hint_text("Filter (Ctrl+F)")
                .desired_width(240.0),
        );
        if app.focus_filter {
            te.request_focus();
            app.focus_filter = false;
        }
    });
    ui.add_space(8.0);

    let mut rows = Vec::new();
    if !shown_left.is_empty() {
        rows.push(Row::Head {
            text: format!("Likely leftovers ({}): review each one before ticking", shown_left.len()),
            warning: true,
        });
        for x in &shown_left {
            rows.push(Row::Left(x.clone()));
        }
    }
    if !shown_left.is_empty() && !shown_large.is_empty() {
        rows.push(Row::Head { text: format!("Large and old files ({})", shown_large.len()), warning: false });
    }
    for f in &shown_large {
        rows.push(Row::File(f.clone()));
    }

    let list_h = (ui.available_height() - 56.0).max(120.0);
    let mut toggle_path: Option<String> = None;
    let mut pin_target: Option<String> = None;
    let mut reveal_target: Option<String> = None;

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
                    .id_salt("large_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, 40.0, rows.len(), |ui, range| {
                        for idx in range {
                            let row = &rows[idx];
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                            match row {
                                Row::Head { text, warning } => {
                                    ui.painter().rect_filled(rect, CornerRadius::ZERO, if *warning { p.warning_soft } else { p.surface_alt });
                                    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));
                                    ui.painter().text(
                                        pos2(rect.left() + 16.0, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        text,
                                        FontId::proportional(12.5),
                                        if *warning { p.warning } else { p.text_muted },
                                    );
                                }
                                Row::Left(item) => {
                                    paint_file_row(
                                        ui,
                                        p,
                                        rect,
                                        &item.path,
                                        item.size,
                                        item.mtime,
                                        Some(&item.reason),
                                        folder.as_deref(),
                                        now,
                                        app.large_sel.contains(&item.path),
                                        &mut toggle_path,
                                        &mut pin_target,
                                        &mut reveal_target,
                                    );
                                }
                                Row::File(f) => {
                                    paint_file_row(
                                        ui,
                                        p,
                                        rect,
                                        &f.path,
                                        f.size,
                                        f.mtime,
                                        None,
                                        folder.as_deref(),
                                        now,
                                        app.large_sel.contains(&f.path),
                                        &mut toggle_path,
                                        &mut pin_target,
                                        &mut reveal_target,
                                    );
                                }
                            }
                        }
                    });
            }
        });

    if let Some(tp) = toggle_path {
        if !app.large_sel.remove(&tp) {
            app.large_sel.insert(tp);
        }
    }
    if let Some(pt) = pin_target {
        app.pin_path(&pt);
    }
    if let Some(rt) = reveal_target {
        app.reveal(&rt);
    }

    // Bottom action bar — visible rows ONLY!
    ui.add_space(10.0);
    let mut selected_paths = Vec::new();
    let mut sel_bytes = 0u64;
    for x in &shown_left {
        if app.large_sel.contains(&x.path) && !app.is_pinned_str(&x.path) {
            selected_paths.push(x.path.clone());
            sel_bytes = sel_bytes.saturating_add(x.size);
        }
    }
    for f in &shown_large {
        if app.large_sel.contains(&f.path) && !app.is_pinned_str(&f.path) {
            selected_paths.push(f.path.clone());
            sel_bytes = sel_bytes.saturating_add(f.size);
        }
    }
    let n = selected_paths.len();

    ui.horizontal(|ui| {
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select large & old", !shown_large.is_empty()).clicked() {
            for f in &shown_large {
                if !app.is_pinned_str(&f.path) {
                    app.large_sel.insert(f.path.clone());
                }
            }
        }
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select none", !app.large_sel.is_empty()).clicked() {
            for x in &shown_left {
                app.large_sel.remove(&x.path);
            }
            for f in &shown_large {
                app.large_sel.remove(&f.path);
            }
        }
        ui.label(
            egui::RichText::new(format!("Selected (visible): {}  ·  {}", widgets::plural(n, "file"), human_size(sel_bytes as f64)))
                .size(13.0)
                .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if n == 0 {
                "Send to Recycle Bin".into()
            } else {
                format!("Send {} to Bin", widgets::plural(n, "file"))
            };
            if widgets::button(ui, p, BtnKind::Danger, Some(Icon::Trash), &label, n > 0 && !working).clicked() {
                app.request_action(
                    "Send to Recycle Bin?",
                    format!(
                        "Send {} ({}) to the Recycle Bin?\n\nNothing is permanently deleted. You can restore them from the Recycle Bin.",
                        widgets::plural(n, "file"),
                        human_size(sel_bytes as f64),
                    ),
                    &label,
                    true,
                    ActionKind::TrashPaths { paths: selected_paths },
                );
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn paint_file_row(
    ui: &mut Ui,
    p: crate::theme::Palette,
    rect: Rect,
    path: &str,
    size: u64,
    mtime: f64,
    reason: Option<&str>,
    root: Option<&str>,
    now: f64,
    checked: bool,
    toggle_path: &mut Option<String>,
    pin_target: &mut Option<String>,
    reveal_target: &mut Option<String>,
) {
    let pin_r = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(26.0, 26.0));
    let row_resp = ui.interact(
        Rect::from_min_max(rect.min, pos2(pin_r.left() - 6.0, rect.bottom())),
        ui.id().with(("lg_row", path)),
        Sense::click(),
    );
    let pin_resp = ui.interact(pin_r, ui.id().with(("lg_pin", path)), Sense::click())
        .on_hover_text("Never touch this file (pin)");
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

    ui.painter().text(
        pos2(pin_r.left() - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        human_size(size as f64),
        FontId::monospace(12.0),
        p.text_muted,
    );
    let age_txt = format!("{} old", widgets::plural(widgets::days_old(mtime, now) as usize, "day"));
    ui.painter().text(
        pos2(pin_r.left() - 96.0, rect.center().y),
        Align2::RIGHT_CENTER,
        age_txt,
        FontId::monospace(11.5),
        p.text_subtle,
    );
    let mut max_name_x = (pin_r.left() - 180.0).max(rect.left() + 120.0);
    if let Some(why) = reason {
        let font = FontId::proportional(11.0);
        let g = ui.painter().layout_no_wrap(why.to_owned(), font.clone(), p.warning);
        let bw = g.size().x + 12.0;
        let br = Rect::from_center_size(pos2(max_name_x - bw * 0.5, rect.center().y), vec2(bw, 20.0));
        ui.painter().rect_filled(br, CornerRadius::same(4), p.warning_soft);
        ui.painter().text(br.center(), Align2::CENTER_CENTER, why, font, p.warning);
        max_name_x = (br.left() - 12.0).max(rect.left() + 100.0);
    }
    let name_r = Rect::from_min_max(pos2(rect.left() + 48.0, rect.top()), pos2(max_name_x, rect.bottom()));
    ui.painter().with_clip_rect(name_r).text(
        pos2(name_r.left(), rect.center().y),
        Align2::LEFT_CENTER,
        widgets::rel_path(path, root),
        FontId::proportional(13.0),
        p.text,
    );

    if pin_resp.hovered() {
        ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
    }
    icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

    if pin_resp.clicked() {
        *pin_target = Some(path.to_owned());
    } else if row_resp.double_clicked() {
        *reveal_target = Some(path.to_owned());
    } else if row_resp.clicked() {
        *toggle_path = Some(path.to_owned());
    }
}
