use declutter_core::fmt::human_size;
use declutter_core::model::{ExportPayload, SimilarFile, SimilarGroup};
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Margin, Rect, Sense, Stroke, Ui};

use crate::app::{ActionKind, DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::thumbs::ThumbState;
use crate::widgets::{self, BtnKind};

enum Row {
    Head { gi: usize, count: usize },
    Item { gi: usize, file: SimilarFile, first: bool },
}

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let working = app.is_working();
    let folder = app.folder.clone();

    let shown_groups: Vec<(usize, SimilarGroup)> = app
        .results
        .similar
        .as_ref()
        .map(|gs| {
            gs.iter()
                .enumerate()
                .filter(|(_, g)| {
                    g.files.iter().any(|f| {
                        widgets::matches_filter(&app.sim_filter, &[widgets::base_name(&f.path), widgets::rel_path(&f.path, folder.as_deref())])
                    })
                })
                .map(|(i, g)| (i, g.clone()))
                .collect()
        })
        .unwrap_or_default();

    widgets::screen_header(
        ui,
        p,
        "Similar images",
        "Visually alike pictures such as bursts, edits and resized copies. At least one per group stays",
        |ui| {
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Export), "Export CSV", !shown_groups.is_empty()).clicked() {
                let groups: Vec<SimilarGroup> = shown_groups.iter().map(|(_, g)| g.clone()).collect();
                app.export_csv("similar", ExportPayload::Similar { groups });
            }
        },
    );

    if !app.settings.similar_images && app.results.similar.is_none() && !matches!(app.status, ScanStatus::Scanning | ScanStatus::Cancelling) {
        let mut enable_and_go = false;
        widgets::empty_state(
            ui,
            p,
            Icon::Image,
            "Similar pictures are turned off",
            "Turn on \"Also find similar pictures\" on Home (or click below) and scan to compare photos side by side.",
            Some(("Turn on & go to Home", &mut enable_and_go)),
        );
        if enable_and_go {
            app.settings.similar_images = true;
            app.save_settings(ui.ctx());
            app.page = Page::Home;
        }
        return;
    }

    if app.results.similar.is_none() {
        let mut go_home = false;
        let (title, body) = match app.status {
            ScanStatus::Scanning | ScanStatus::Cancelling => ("Comparing pictures…", "Groups appear as soon as perceptual hashing completes."),
            ScanStatus::Cancelled | ScanStatus::Error => ("The scan stopped before similar pictures.", "Scan again on Home to see these results."),
            _ => ("Scan a folder on Home first.", "Pick a folder and click Scan, then come back here."),
        };
        widgets::empty_state(ui, p, Icon::Image, title, body, Some(("Go to Home", &mut go_home)));
        if go_home {
            app.page = Page::Home;
        }
        return;
    }

    if app.results.similar.as_ref().is_some_and(Vec::is_empty) {
        widgets::empty_state(ui, p, Icon::Check, "No similar pictures found", "No resized, compressed or burst matches were detected", None);
        return;
    }

    ui.horizontal(|ui| {
        let te = ui.add(
            egui::TextEdit::singleline(&mut app.sim_filter)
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
    for (gi, g) in &shown_groups {
        rows.push(Row::Head { gi: *gi, count: g.files.len() });
        for (k, f) in g.files.iter().enumerate() {
            rows.push(Row::Item { gi: *gi, file: f.clone(), first: k == 0 });
        }
    }

    let preview_w = (ui.available_width() * 0.36).clamp(240.0, 380.0);
    let list_w = (ui.available_width() - 4.0 - preview_w - 14.0).max(300.0);
    let body_h = (ui.available_height() - 56.0).max(160.0);

    let mut toggle_item: Option<(usize, String)> = None;
    let mut pin_target: Option<String> = None;
    let mut reveal_target: Option<String> = None;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // Virtualized list
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(10))
            .show(ui, |ui| ui.vertical(|ui| {
                ui.set_min_size(vec2(list_w, body_h));
                ui.set_max_size(vec2(list_w, body_h));
                egui::ScrollArea::vertical()
                    .id_salt("sim_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, 40.0, rows.len(), |ui, range| {
                        for idx in range {
                            let row = &rows[idx];
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                            match row {
                                Row::Head { gi, count } => {
                                    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.surface_alt);
                                    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));
                                    ui.painter().text(
                                        pos2(rect.left() + 14.0, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        format!("Group {}  ·  {}", gi + 1, widgets::plural(*count, "picture")),
                                        FontId::proportional(12.5),
                                        p.text_muted,
                                    );
                                }
                                Row::Item { gi, file, first } => {
                                    let checked = app.sim_sel.contains(&file.path);
                                    let focused = app.sim_active_file.as_deref() == Some(file.path.as_str());
                                    let pin_r = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(26.0, 26.0));
                                    let row_resp = ui.interact(
                                        Rect::from_min_max(rect.min, pos2(pin_r.left() - 6.0, rect.bottom())),
                                        ui.id().with(("sim_row", &file.path)),
                                        Sense::click(),
                                    );
                                    let pin_resp = ui.interact(pin_r, ui.id().with(("sim_pin", &file.path)), Sense::click())
                                        .on_hover_text("Never touch this picture (pin)");
                                    let bg = if checked {
                                        p.selected
                                    } else if focused {
                                        p.accent_soft.gamma_multiply(0.55)
                                    } else if row_resp.hovered() {
                                        p.surface_hover
                                    } else {
                                        p.surface
                                    };
                                    ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
                                    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));

                                    let cb_r = Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), vec2(18.0, 18.0));
                                    widgets::checkbox_visual(ui.painter(), p, cb_r, checked, false);

                                    let tag = if *first {
                                        "Largest".into()
                                    } else {
                                        format!("d={}", file.distance)
                                    };
                                    ui.painter().text(
                                        pos2(pin_r.left() - 10.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        format!("{}×{} · {} · {tag}", file.width, file.height, human_size(file.size as f64)),
                                        FontId::monospace(11.0),
                                        p.text_subtle,
                                    );
                                    let max_x = (pin_r.left() - 190.0).max(rect.left() + 100.0);
                                    let name_r = Rect::from_min_max(pos2(rect.left() + 44.0, rect.top()), pos2(max_x, rect.bottom()));
                                    ui.painter().with_clip_rect(name_r).text(
                                        pos2(name_r.left(), rect.center().y),
                                        Align2::LEFT_CENTER,
                                        widgets::base_name(&file.path),
                                        FontId::proportional(13.0),
                                        p.text,
                                    );
                                    if pin_resp.hovered() {
                                        ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
                                    }
                                    icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

                                    if pin_resp.clicked() {
                                        pin_target = Some(file.path.clone());
                                    } else if row_resp.double_clicked() {
                                        reveal_target = Some(file.path.clone());
                                    } else if row_resp.clicked() {
                                        app.sim_active_group = Some(*gi);
                                        app.sim_active_file = Some(file.path.clone());
                                        toggle_item = Some((*gi, file.path.clone()));
                                    }
                                }
                            }
                        }
                    });
            }));

        // REAL side-by-side image preview pane!
        ui.add_space(14.0);
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| ui.vertical(|ui| {
                ui.set_min_size(vec2(preview_w - 28.0, body_h - 28.0));
                ui.set_max_size(vec2(preview_w - 28.0, body_h - 28.0));
                egui::ScrollArea::vertical().id_salt("similar_preview").show(ui, |ui| {
                    ui.label(egui::RichText::new("Side-by-side preview").size(14.5).strong().color(p.text));
                    ui.add_space(8.0);
                    let active_group = app
                        .sim_active_group
                        .and_then(|i| app.results.similar.as_ref().and_then(|gs| gs.get(i).cloned()));
                    if let Some(group) = active_group {
                        let reference = group.files.first();
                        let candidate = app
                            .sim_active_file
                            .as_deref()
                            .and_then(|fp| group.files.iter().find(|f| f.path == fp))
                            .or_else(|| group.files.get(1));
                        let thumb_h = ((body_h - 190.0) * 0.5).clamp(110.0, 220.0);
                        let thumb_w = preview_w - 32.0;

                        for (role, f_opt) in [("Reference (largest)", reference), ("Selected picture", candidate)] {
                            if let Some(f) = f_opt {
                                ui.label(egui::RichText::new(role).size(11.5).strong().color(p.text_subtle));
                                match app.thumbs.get(ui.ctx(), &f.path) {
                                    ThumbState::Ready(tex) => {
                                        ui.add(egui::Image::new(&tex).max_size(vec2(thumb_w, thumb_h)).corner_radius(CornerRadius::same(6)));
                                    }
                                    ThumbState::Loading => {
                                        ui.label(egui::RichText::new("Decoding image…").size(12.0).color(p.text_subtle));
                                    }
                                    ThumbState::Failed => {
                                        ui.label(egui::RichText::new("Preview unavailable.").size(12.0).color(p.text_subtle));
                                    }
                                }
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{} ({}×{}, {})", widgets::base_name(&f.path), f.width, f.height, human_size(f.size as f64))).size(11.5).color(p.text_muted));
                                });
                                if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Open), "Show in Explorer", true).clicked() {
                                    reveal_target = Some(f.path.clone());
                                }
                                ui.add_space(6.0);
                            }
                        }
                    } else {
                        ui.label(egui::RichText::new("Click any picture to compare it with the largest image in its group.").color(p.text_muted));
                    }
                });
            }));
    });

    // Enforce keep-one rule on toggle!
    if let Some((gi, path)) = toggle_item {
        if app.sim_sel.contains(&path) {
            app.sim_sel.remove(&path);
        } else if let Some(g) = app.results.similar.as_ref().and_then(|gs| gs.get(gi)) {
            let currently = g.files.iter().filter(|f| app.sim_sel.contains(&f.path)).count();
            if currently + 1 >= g.files.len() {
                app.toast("Keep at least one picture in each group.", true);
            } else {
                app.sim_sel.insert(path);
            }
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
    let mut sel_count = 0usize;
    let mut sel_bytes = 0u64;
    for (_, g) in &shown_groups {
        let rm: Vec<String> = g
            .files
            .iter()
            .filter(|f| app.sim_sel.contains(&f.path) && !app.is_pinned_str(&f.path))
            .map(|f| f.path.clone())
            .collect();
        if !rm.is_empty() && rm.len() < g.files.len() {
            for f in &g.files {
                if rm.contains(&f.path) {
                    sel_bytes = sel_bytes.saturating_add(f.size);
                }
            }
            sel_count += rm.len();
            removals.push(rm);
        }
    }

    ui.horizontal(|ui| {
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select smaller copies", !shown_groups.is_empty()).clicked() {
            for (_, g) in &shown_groups {
                if let Some(first) = g.files.first() {
                    app.sim_sel.remove(&first.path);
                }
                for f in g.files.iter().skip(1) {
                    if !app.is_pinned_str(&f.path) {
                        app.sim_sel.insert(f.path.clone());
                    }
                }
            }
        }
        if widgets::button(ui, p, BtnKind::Subtle, None, "Clear", !app.sim_sel.is_empty()).clicked() {
            for (_, g) in &shown_groups {
                for f in &g.files {
                    app.sim_sel.remove(&f.path);
                }
            }
        }
        ui.label(
            egui::RichText::new(format!(
                "{} selected  ·  {}",
                widgets::plural(sel_count, "picture"),
                human_size(sel_bytes as f64)
            ))
            .size(13.0)
            .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if sel_count == 0 {
                "Send to Recycle Bin".into()
            } else {
                format!("Send {} to Bin", widgets::plural(sel_count, "picture"))
            };
            if widgets::button(ui, p, BtnKind::Danger, Some(Icon::Trash), &label, sel_count > 0 && !working).clicked() {
                app.request_action(
                    "Send similar pictures to Recycle Bin?",
                    format!(
                        "Send {} ({}) to the Recycle Bin?\n\nAt least one picture in every group stays.",
                        widgets::plural(sel_count, "picture"),
                        human_size(sel_bytes as f64),
                    ),
                    &label,
                    true,
                    ActionKind::TrashSimilar { removals },
                );
            }
        });
    });
}
