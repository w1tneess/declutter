use declutter_core::model::ExportPayload;
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Rect, Sense, Stroke, Ui};

use crate::app::{ActionKind, DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let working = app.is_working();
    let folder = app.folder.clone();

    let visible: Vec<String> = app
        .results
        .empty_dirs
        .as_ref()
        .map(|ds| {
            ds.iter()
                .filter(|d| widgets::matches_filter(&app.empty_filter, &[widgets::rel_path(d, folder.as_deref())]))
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    widgets::screen_header(
        ui,
        p,
        "Empty folders",
        "Folders containing no files at any depth (desktop.ini and Thumbs.db ignored). Removed deepest first.",
        |ui| {
            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Export), "Export CSV", !visible.is_empty()).clicked() {
                app.export_csv("empty-folders", ExportPayload::EmptyDirs { dirs: visible.clone() });
            }
        },
    );

    if app.results.empty_dirs.is_none() {
        let mut go_home = false;
        let (title, body) = match app.status {
            ScanStatus::Scanning | ScanStatus::Cancelling => ("Looking for empty folders…", "Results appear as soon as this phase finishes."),
            ScanStatus::Cancelled | ScanStatus::Error => ("The scan stopped before empty folder checks.", "Scan again on Home to see these results."),
            _ => ("Scan a folder on Home first.", "Pick a folder and click Scan, then come back here."),
        };
        widgets::empty_state(ui, p, Icon::Folder, title, body, Some(("Go to Home", &mut go_home)));
        if go_home {
            app.page = Page::Home;
        }
        return;
    }

    if app.results.empty_dirs.as_ref().is_some_and(Vec::is_empty) {
        widgets::empty_state(ui, p, Icon::Check, "No empty folders. Nice.", "Every folder here holds files or is protected.", None);
        return;
    }

    ui.horizontal(|ui| {
        let te = ui.add(
            egui::TextEdit::singleline(&mut app.empty_filter)
                .hint_text("Filter by folder name… (Ctrl+F)")
                .desired_width(260.0),
        );
        if app.focus_filter {
            te.request_focus();
            app.focus_filter = false;
        }
    });
    ui.add_space(8.0);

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
            if visible.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("No folders match your filter.").color(p.text_muted));
                });
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("empty_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, 42.0, visible.len(), |ui, range| {
                        for idx in range {
                            let d = &visible[idx];
                            let checked = app.empty_sel.contains(d);
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
                            let pin_r = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), vec2(26.0, 26.0));
                            let row_resp = ui.interact(
                                Rect::from_min_max(rect.min, pos2(pin_r.left() - 6.0, rect.bottom())),
                                ui.id().with(("emp_row", d)),
                                Sense::click(),
                            );
                            let pin_resp = ui.interact(pin_r, ui.id().with(("emp_pin", d)), Sense::click())
                                .on_hover_text("Never touch this folder (pin)");
                            let bg = if checked { p.selected } else if row_resp.hovered() { p.surface_hover } else { p.surface };
                            ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
                            ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, p.border));

                            let cb_r = Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y), vec2(18.0, 18.0));
                            widgets::checkbox_visual(ui.painter(), p, cb_r, checked, false);

                            let fic = Rect::from_center_size(pos2(rect.left() + 52.0, rect.center().y), vec2(16.0, 16.0));
                            icons::paint(ui.painter(), fic, Icon::Folder, p.accent);

                            let name_r = Rect::from_min_max(pos2(rect.left() + 68.0, rect.top()), pos2(pin_r.left() - 12.0, rect.bottom()));
                            ui.painter().with_clip_rect(name_r).text(
                                pos2(name_r.left(), rect.center().y),
                                Align2::LEFT_CENTER,
                                widgets::rel_path(d, folder.as_deref()),
                                FontId::proportional(13.0),
                                p.text,
                            );
                            if pin_resp.hovered() {
                                ui.painter().rect_filled(pin_r, CornerRadius::same(5), p.surface_hover);
                            }
                            icons::paint(ui.painter(), pin_r.shrink(5.0), Icon::Pin, if pin_resp.hovered() { p.accent } else { p.text_subtle });

                            if pin_resp.clicked() {
                                pin_target = Some(d.clone());
                            } else if row_resp.double_clicked() {
                                reveal_target = Some(d.clone());
                            } else if row_resp.clicked() {
                                toggle_path = Some(d.clone());
                            }
                        }
                    });
            }
        });

    if let Some(tp) = toggle_path {
        if !app.empty_sel.remove(&tp) {
            app.empty_sel.insert(tp);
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
    let selected: Vec<String> = visible
        .iter()
        .filter(|d| app.empty_sel.contains(*d) && !app.is_pinned_str(d))
        .cloned()
        .collect();
    let n = selected.len();

    ui.horizontal(|ui| {
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select all", !visible.is_empty()).clicked() {
            for d in &visible {
                if !app.is_pinned_str(d) {
                    app.empty_sel.insert(d.clone());
                }
            }
        }
        if widgets::button(ui, p, BtnKind::Subtle, None, "Select none", !app.empty_sel.is_empty()).clicked() {
            for d in &visible {
                app.empty_sel.remove(d);
            }
        }
        ui.label(
            egui::RichText::new(format!("Selected (visible): {}", widgets::plural(n, "folder")))
                .size(13.0)
                .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if n == 0 {
                "Send to Recycle Bin".into()
            } else {
                format!("Send {} to Bin", widgets::plural(n, "folder"))
            };
            if widgets::button(ui, p, BtnKind::Danger, Some(Icon::Trash), &label, n > 0 && !working).clicked() {
                app.request_action(
                    "Send empty folders to Recycle Bin?",
                    format!(
                        "Send {} to the Recycle Bin?\n\nEach folder is re-checked right before removal; any folder that now contains files is skipped.",
                        widgets::plural(n, "empty folder"),
                    ),
                    &label,
                    true,
                    ActionKind::TrashEmpty { paths: selected },
                );
            }
        });
    });
}
