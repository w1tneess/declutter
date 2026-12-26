use declutter_core::fmt::human_size;
use declutter_core::model::{DupGroup, ExportPayload, FileRef, Redownload};
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Margin, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{ActionKind, DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::thumbs::{is_previewable_image, ThumbState};
use crate::widgets::{self, BtnKind};

enum Row {
    DupHead { idx: usize, name: String, count: usize, size: u64 },
    DupFile { file: FileRef, group_idx: usize },
    RedlHead { count: usize },
    RedlItem(Redownload),
}

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let working = app.is_working();
    let folder = app.folder.clone();

    let shown_groups: Vec<(usize, DupGroup)> = app
        .results
        .duplicates
        .as_ref()
        .map(|gs| {
            gs.iter()
                .enumerate()
                .filter(|(_, g)| {
                    g.files.iter().any(|f| {
                        widgets::matches_filter(&app.dup_filter, &[widgets::base_name(&f.path), widgets::rel_path(&f.path, folder.as_deref())])
                    })
                })
                .map(|(i, g)| (i, g.clone()))
                .collect()
        })
        .unwrap_or_default();

    let shown_redl: Vec<Redownload> = app
        .results
        .redownloads
        .as_ref()
        .map(|rs| {
            rs.iter()
                .filter(|r| {
                    widgets::matches_filter(
                        &app.dup_filter,
                        &[widgets::base_name(&r.copy.path), widgets::base_name(&r.original.path)],
                    )
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    widgets::screen_header(
        ui,
        p,
        "Duplicates",
        "Identical files matched by SHA-256 (NTFS hard links excluded). Oldest copy stays unless you pick another",
        |ui| {
            let can_export = !shown_groups.is_empty() || !shown_redl.is_empty();
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Export), "Export CSV", can_export).clicked() {
                if !shown_groups.is_empty() {
                    let groups: Vec<DupGroup> = shown_groups.iter().map(|(_, g)| g.clone()).collect();
                    app.export_csv("duplicates", ExportPayload::Duplicates { groups });
                } else {
                    app.export_csv("redownloads", ExportPayload::Redownloads { pairs: shown_redl.clone() });
                }
            }
            if !shown_groups.is_empty()
                && !shown_redl.is_empty()
                && widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Export), "Re-downloads CSV", true).clicked()
            {
                app.export_csv("redownloads", ExportPayload::Redownloads { pairs: shown_redl.clone() });
            }
        },
    );

    if app.results.duplicates.is_some() {
        ui.horizontal(|ui| {
            let te = ui.add(
                egui::TextEdit::singleline(&mut app.dup_filter)
                    .hint_text("Filter (Ctrl+F)")
                    .desired_width(240.0),
            );
            if app.focus_filter {
                te.request_focus();
                app.focus_filter = false;
            }
        });
        ui.add_space(8.0);
    }

    if app.results.duplicates.is_none() || app.results.redownloads.is_none() {
        let mut go_home = false;
        let (title, body) = match app.status {
            ScanStatus::Scanning | ScanStatus::Cancelling => ("Looking for duplicates…", "Results appear as soon as hashing finishes."),
            ScanStatus::Cancelled | ScanStatus::Error => ("The scan stopped before duplicate checks.", "Scan again on Home to see these results."),
            _ => ("Scan a folder on Home first.", "Pick a folder and click Scan, then come back here."),
        };
        widgets::empty_state(ui, p, Icon::Copy, title, body, Some(("Go to Home", &mut go_home)));
        if go_home {
            app.page = Page::Home;
        }
        return;
    }

    if app.results.duplicates.as_ref().is_some_and(Vec::is_empty)
        && app.results.redownloads.as_ref().is_some_and(Vec::is_empty)
    {
        widgets::empty_state(ui, p, Icon::Check, "No duplicates found", "Every file scanned has unique content", None);
        return;
    }

    let mut rows = Vec::new();
    for (idx, g) in &shown_groups {
        let first_name = g.files.first().map(|f| widgets::base_name(&f.path).to_owned()).unwrap_or_default();
        rows.push(Row::DupHead {
            idx: *idx,
            name: first_name,
            count: g.files.len(),
            size: g.size,
        });
        for f in &g.files {
            rows.push(Row::DupFile { file: f.clone(), group_idx: *idx });
        }
    }
    if !shown_redl.is_empty() {
        rows.push(Row::RedlHead { count: shown_redl.len() });
        for pair in &shown_redl {
            rows.push(Row::RedlItem(pair.clone()));
        }
    }

    let show_preview = app.dup_active.as_deref().is_some_and(is_previewable_image);
    let preview_w = if show_preview && ui.available_width() > 760.0 { 250.0 } else { 0.0 };
    let list_h = (ui.available_height() - 56.0).max(120.0);
    let list_w = (ui.available_width() - 4.0 - if preview_w > 0.0 { preview_w + 14.0 } else { 0.0 }).max(320.0);

    let mut toggle_dup: Option<(String, usize)> = None;
    let mut toggle_redl: Option<String> = None;
    let mut set_keeper: Option<(usize, String)> = None;
    let mut pin_target: Option<String> = None;
    let mut reveal_target: Option<String> = None;
    let now = app.now_unix();

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(10))
            .show(ui, |ui| ui.vertical(|ui| {
                ui.set_min_size(vec2(list_w, list_h));
                ui.set_max_size(vec2(list_w, list_h));
                if rows.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(egui::RichText::new("No files match your filter.").color(p.text_muted));
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("dup_scroll")
                        .auto_shrink([false, false])
                        .show_rows(ui, 40.0, rows.len(), |ui, range| {
                            for idx in range {
                                let row = &rows[idx];
                                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                                match row {
                                    Row::DupHead { idx: gi, name, count, size } => {
                                        ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface_alt);
                                        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));
                                        let reclaim = size.saturating_mul(count.saturating_sub(1) as u64);
                                        ui.painter().text(
                                            pos2(rect.left() + 16.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            format!("{name}  ·  {count} copies  ·  {} each  ({} reclaimable)", human_size(*size as f64), human_size(reclaim as f64)),
                                            FontId::proportional(12.5),
                                            p.text_muted,
                                        );
                                        let _ = gi;
                                    }
                                    Row::DupFile { file, group_idx } => {
                                        let kept = app.dup_keep.contains(&file.path);
                                        let checked = !kept && app.dup_sel.contains(&file.path);
                                        let pin_r = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(26.0, 26.0));
                                        let keep_r = Rect::from_center_size(pos2(pin_r.left() - 60.0, rect.center().y), vec2(96.0, 25.0));
                                        let row_resp = ui.interact(
                                            Rect::from_min_max(rect.min, pos2(keep_r.left() - 6.0, rect.bottom())),
                                            ui.id().with(("dup_row", &file.path)),
                                            Sense::click(),
                                        );
                                        let pin_resp = ui.interact(pin_r, ui.id().with(("dup_pin", &file.path)), Sense::click())
                                            .on_hover_text("Never touch this file (pin)");
                                        let keep_resp = if kept {
                                            None
                                        } else {
                                            Some(ui.interact(keep_r, ui.id().with(("dup_keep", &file.path)), Sense::click()))
                                        };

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
                                        widgets::checkbox_visual(ui.painter(), p, cb_r, checked, kept);

                                        if kept {
                                            ui.painter().rect_filled(keep_r, CornerRadius::same(6), p.accent_soft);
                                            ui.painter().text(keep_r.center(), Align2::CENTER_CENTER, "Keep", FontId::proportional(11.5), p.accent_text);
                                        } else if let Some(ref kr) = keep_resp {
                                            if kr.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            ui.painter().rect_filled(
                                                keep_r,
                                                CornerRadius::same(6),
                                                if kr.hovered() { p.accent_soft } else { p.surface_alt },
                                            );
                                            ui.painter().rect_stroke(
                                                keep_r,
                                                CornerRadius::same(6),
                                                Stroke::new(1.0_f32, if kr.hovered() { p.accent } else { p.border }),
                                                StrokeKind::Inside,
                                            );
                                            ui.painter().text(
                                                keep_r.center(),
                                                Align2::CENTER_CENTER,
                                                "Keep this one",
                                                FontId::proportional(11.5),
                                                p.accent_text,
                                            );
                                        }

                                        let age_txt = format!("{} old", widgets::plural(widgets::days_old(file.mtime, now) as usize, "day"));
                                        ui.painter().text(
                                            pos2(keep_r.left() - 12.0, rect.center().y),
                                            Align2::RIGHT_CENTER,
                                            age_txt,
                                            FontId::monospace(11.5),
                                            p.text_subtle,
                                        );

                                        let max_x = (keep_r.left() - 90.0).max(rect.left() + 120.0);
                                        let name_r = Rect::from_min_max(pos2(rect.left() + 48.0, rect.top()), pos2(max_x, rect.bottom()));
                                        ui.painter().with_clip_rect(name_r).text(
                                            pos2(name_r.left(), rect.center().y),
                                            Align2::LEFT_CENTER,
                                            widgets::rel_path(&file.path, folder.as_deref()),
                                            FontId::proportional(13.0),
                                            p.text,
                                        );

                                        if pin_resp.hovered() {
                                            ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
                                        }
                                        icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

                                        if pin_resp.clicked() {
                                            pin_target = Some(file.path.clone());
                                        } else if keep_resp.is_some_and(|r| r.clicked()) {
                                            set_keeper = Some((*group_idx, file.path.clone()));
                                        } else if row_resp.double_clicked() {
                                            reveal_target = Some(file.path.clone());
                                        } else if row_resp.clicked() {
                                            app.dup_active = Some(file.path.clone());
                                            if !kept {
                                                toggle_dup = Some((file.path.clone(), *group_idx));
                                            }
                                        }
                                    }
                                    Row::RedlHead { count } => {
                                        ui.painter().rect_filled(rect, CornerRadius::ZERO, p.warning_soft);
                                        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));
                                        ui.painter().text(
                                            pos2(rect.left() + 16.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            format!("Possible re-downloads ({count}): similar size, not identical. Never preselected; original stays"),
                                            FontId::proportional(12.0),
                                            p.warning,
                                        );
                                    }
                                    Row::RedlItem(pair) => {
                                        let checked = app.redl_sel.contains(&pair.copy.path);
                                        let pin_r = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(26.0, 26.0));
                                        let row_resp = ui.interact(
                                            Rect::from_min_max(rect.min, pos2(pin_r.left() - 6.0, rect.bottom())),
                                            ui.id().with(("redl_row", &pair.copy.path)),
                                            Sense::click(),
                                        );
                                        let pin_resp = ui.interact(pin_r, ui.id().with(("redl_pin", &pair.copy.path)), Sense::click())
                                            .on_hover_text("Never touch this file (pin)");
                                        let bg = if checked { p.selected } else if row_resp.hovered() { p.surface_hover } else { p.surface };
                                        ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
                                        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));

                                        let cb_r = Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y), vec2(18.0, 18.0));
                                        widgets::checkbox_visual(ui.painter(), p, cb_r, checked, false);

                                        let diff = size_pair(pair.copy.size, pair.original.size);
                                        ui.painter().text(
                                            pos2(pin_r.left() - 12.0, rect.center().y),
                                            Align2::RIGHT_CENTER,
                                            diff,
                                            FontId::monospace(11.5),
                                            p.warning,
                                        );
                                        let max_x = (pin_r.left() - 180.0).max(rect.left() + 120.0);
                                        let name_r = Rect::from_min_max(pos2(rect.left() + 48.0, rect.top()), pos2(max_x, rect.bottom()));
                                        ui.painter().with_clip_rect(name_r).text(
                                            pos2(name_r.left(), rect.center().y),
                                            Align2::LEFT_CENTER,
                                            format!("{}  (original: {})", widgets::base_name(&pair.copy.path), widgets::base_name(&pair.original.path)),
                                            FontId::proportional(12.5),
                                            p.text,
                                        );
                                        if pin_resp.hovered() {
                                            ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
                                        }
                                        icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

                                        if pin_resp.clicked() {
                                            pin_target = Some(pair.copy.path.clone());
                                        } else if row_resp.double_clicked() {
                                            reveal_target = Some(pair.copy.path.clone());
                                        } else if row_resp.clicked() {
                                            app.dup_active = Some(pair.copy.path.clone());
                                            toggle_redl = Some(pair.copy.path.clone());
                                        }
                                    }
                                }
                            }
                        });
                }
            }));

        // Optional image preview card
        if preview_w > 0.0 {
            ui.add_space(14.0);
            if let Some(ref active_path) = app.dup_active.clone() {
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| ui.vertical(|ui| {
                        ui.set_min_size(vec2(preview_w - 28.0, list_h - 28.0));
                        ui.set_max_size(vec2(preview_w - 28.0, list_h - 28.0));
                        egui::ScrollArea::vertical().id_salt("duplicates_preview").show(ui, |ui| {
                            ui.label(egui::RichText::new("Preview").strong().color(p.text));
                            ui.add_space(8.0);
                            match app.thumbs.get(ui.ctx(), active_path) {
                                ThumbState::Ready(tex) => {
                                    let avail = vec2(preview_w - 30.0, 200.0);
                                    ui.add(egui::Image::new(&tex).max_size(avail).corner_radius(CornerRadius::same(6)));
                                }
                                ThumbState::Loading => {
                                    ui.label(egui::RichText::new("Loading preview…").color(p.text_subtle));
                                }
                                ThumbState::Failed => {
                                    ui.label(egui::RichText::new("Preview unavailable.").color(p.text_subtle));
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new(widgets::base_name(active_path)).strong().size(12.5).color(p.text));
                            ui.label(egui::RichText::new(widgets::parent_rel(active_path, folder.as_deref())).size(11.5).color(p.text_subtle));
                            ui.add_space(10.0);
                            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Open), "Show in Explorer", true).clicked() {
                                reveal_target = Some(active_path.clone());
                            }
                        });
                    }));
            }
        }
    });

    if let Some((gi, keeper)) = set_keeper {
        if let Some(g) = app.results.duplicates.as_ref().and_then(|gs| gs.get(gi)) {
            for f in &g.files {
                app.dup_keep.remove(&f.path);
            }
            app.dup_keep.insert(keeper.clone());
            app.dup_sel.remove(&keeper);
        }
    }
    if let Some((path, _)) = toggle_dup {
        if !app.dup_sel.remove(&path) {
            app.dup_sel.insert(path);
        }
    }
    if let Some(path) = toggle_redl {
        if !app.redl_sel.remove(&path) {
            app.redl_sel.insert(path);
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
    let mut removals: Vec<Vec<String>> = Vec::new();
    let mut sel_bytes: u64 = 0;
    let mut dup_n: usize = 0;
    for (_, g) in &shown_groups {
        let rm: Vec<String> = g
            .files
            .iter()
            .filter(|f| app.dup_sel.contains(&f.path) && !app.dup_keep.contains(&f.path) && !app.is_pinned_str(&f.path))
            .map(|f| f.path.clone())
            .collect();
        if !rm.is_empty() && rm.len() < g.files.len() {
            sel_bytes = sel_bytes.saturating_add(g.size.saturating_mul(rm.len() as u64));
            dup_n += rm.len();
            removals.push(rm);
        }
    }
    let selected_redl: Vec<Redownload> = shown_redl
        .iter()
        .filter(|r| app.redl_sel.contains(&r.copy.path) && !app.is_pinned_str(&r.copy.path))
        .cloned()
        .collect();
    for r in &selected_redl {
        sel_bytes = sel_bytes.saturating_add(r.copy.size);
    }
    let total_sel = dup_n + selected_redl.len();

    ui.horizontal(|ui| {
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select copies", !shown_groups.is_empty()).clicked() {
            for (_, g) in &shown_groups {
                for f in &g.files {
                    if !app.dup_keep.contains(&f.path) && !app.is_pinned_str(&f.path) {
                        app.dup_sel.insert(f.path.clone());
                    }
                }
            }
        }
        if widgets::button(ui, p, BtnKind::Subtle, None, "Clear", total_sel > 0 || !app.dup_sel.is_empty() || !app.redl_sel.is_empty()).clicked() {
            for (_, g) in &shown_groups {
                for f in &g.files {
                    app.dup_sel.remove(&f.path);
                }
            }
            for r in &shown_redl {
                app.redl_sel.remove(&r.copy.path);
            }
        }
        ui.label(
            egui::RichText::new(format!(
                "{} selected  ·  {}",
                widgets::plural(total_sel, "item"),
                human_size(sel_bytes as f64)
            ))
            .size(13.0)
            .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if total_sel == 0 {
                "Send to Recycle Bin".into()
            } else {
                format!("Send {} to Bin", widgets::plural(total_sel, "item"))
            };
            if widgets::button(ui, p, BtnKind::Danger, Some(Icon::Trash), &label, total_sel > 0 && !working).clicked() {
                app.request_action(
                    "Send to Recycle Bin?",
                    format!(
                        "Send {} ({}) to the Recycle Bin?\n\nAt least one copy of every duplicate group stays. You can restore items from the Recycle Bin.",
                        widgets::plural(total_sel, "item"),
                        human_size(sel_bytes as f64),
                    ),
                    &label,
                    true,
                    ActionKind::TrashDuplicates {
                        removals,
                        redownloads: selected_redl,
                    },
                );
            }
        });
    });
}

fn size_pair(a: u64, b: u64) -> String {
    let ha = human_size(a as f64);
    let hb = human_size(b as f64);
    if ha != hb {
        format!("{ha} vs {hb}")
    } else {
        format!("{} B vs {} B", widgets::format_num(a), widgets::format_num(b))
    }
}
