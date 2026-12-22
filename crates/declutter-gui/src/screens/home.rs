use declutter_core::fmt::human_size;
use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        widgets::screen_header(
            ui,
            p,
            "Tidy up a folder",
            "1. Pick a folder   2. Scan   3. Review every tab. Nothing changes until you confirm.",
            |_ui| {},
        );

        let scanning = matches!(app.status, ScanStatus::Scanning | ScanStatus::Cancelling);
        let started = scanning
            || matches!(app.status, ScanStatus::Done | ScanStatus::Cancelled)
            || app.results.sort.is_some();

        // Hero drop zone / folder card
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if app.folder.is_none() {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0);
                    let (ir, _) = ui.allocate_exact_size(vec2(54.0, 54.0), Sense::hover());
                    ui.painter().rect_filled(ir, CornerRadius::same(14), p.accent_soft);
                    icons::paint(ui.painter(), ir.shrink(14.0), Icon::Folder, p.accent_text);
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Drop a folder here, or pick one below").size(19.0).strong().color(p.text));
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new("Drag any folder from File Explorer onto this window. Removals always go to the Recycle Bin.")
                            .size(13.0)
                            .color(p.text_muted),
                    );
                    ui.add_space(16.0);
                });
            }

            ui.horizontal_wrapped(|ui| {
                let quick = [
                    ("Downloads", app.quick.downloads.clone()),
                    ("Desktop", app.quick.desktop.clone()),
                    ("Documents", app.quick.documents.clone()),
                ];
                for (label, path) in quick {
                    let resp = widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Folder), label, !path.is_empty())
                        .on_hover_text(&path);
                    if resp.clicked() {
                        app.choose_folder(path, false);
                    }
                }
                if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Open), "Choose folder…", true).clicked() {
                    app.pick_folder_dialog();
                }
            });

            if let Some(folder) = app.folder.clone() {
                ui.add_space(12.0);
                widgets::subtle_card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        icons::paint(ui.painter(), ir, Icon::Folder, p.accent);
                        ui.label(egui::RichText::new(&folder).monospace().size(12.5).color(p.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Open), "Open", true).clicked() {
                                app.reveal(&folder);
                            }
                        });
                    });
                });
            }
        });

        // Scan CTA row
        if app.folder.is_some() {
            ui.add_space(12.0);
            widgets::card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let label = if scanning {
                        "Scanning…"
                    } else if started {
                        "Scan again"
                    } else {
                        "Scan folder"
                    };
                    if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Search), label, !app.is_working()).clicked() {
                        app.start_scan(ui.ctx());
                    }
                    ui.add_space(16.0);
                    let mut sim = app.settings.similar_images;
                    if widgets::toggle_switch(ui, p, &mut sim).changed() {
                        app.settings.similar_images = sim;
                        app.save_settings(ui.ctx());
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(egui::RichText::new("Also find similar pictures").size(13.5).color(p.text));
                        ui.label(egui::RichText::new("Detects bursts, edits and resized copies (cached after first scan).").size(12.0).color(p.text_subtle));
                    });
                });
            });
        }

        // Error banner
        if app.status == ScanStatus::Error {
            ui.add_space(12.0);
            egui::Frame::new()
                .fill(p.danger_soft)
                .stroke(Stroke::new(1.0_f32, p.danger))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                        icons::paint(ui.painter(), ir, Icon::Warning, p.danger_text);
                        ui.label(egui::RichText::new(&app.message).color(p.text));
                    });
                });
        }

        // Summary cards grid
        if started {
            ui.add_space(14.0);
            let (c_sort, c_dup, c_sim, c_large, c_empty, reclaim) = app.counts();
            let mut cards: Vec<(Page, Icon, &str, Option<usize>, String)> = vec![
                (Page::Sort, Icon::Sort, "Files to sort", c_sort, "Loose top-level files".into()),
                (
                    Page::Duplicates,
                    Icon::Copy,
                    "Duplicates",
                    c_dup,
                    reclaim.map_or_else(|| "Exact copies & re-downloads".into(), |b| format!("{} reclaimable", human_size(b as f64))),
                ),
            ];
            if app.settings.similar_images || app.results.similar.is_some() {
                cards.push((Page::Similar, Icon::Image, "Similar pictures", c_sim, "Side-by-side preview".into()));
            }
            cards.push((Page::LargeOld, Icon::Storage, "Large, old & leftovers", c_large, "Includes space breakdown".into()));
            cards.push((Page::Empty, Icon::Folder, "Empty folders", c_empty, "Safe deepest-first cleanup".into()));

            let cols = if ui.available_width() > 780.0 { 3 } else { 2 };
            let gap = 12.0;
            let card_w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
            for chunk in cards.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &(page, icon, title, num, ref hint) in chunk {
                        let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 128.0), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let painter = ui.painter();
                        let bg = if resp.hovered() { p.surface_hover } else { p.surface };
                        let brd = if resp.hovered() { p.accent } else { p.border };
                        painter.add(p.card_shadow.as_shape(rect, CornerRadius::same(10)));
                        painter.rect_filled(rect, CornerRadius::same(10), bg);
                        painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, brd), StrokeKind::Inside);

                        let ic_bg = Rect::from_min_size(rect.min + vec2(16.0, 16.0), vec2(32.0, 32.0));
                        painter.rect_filled(ic_bg, CornerRadius::same(8), p.accent_soft);
                        icons::paint(painter, ic_bg.shrink(7.0), icon, p.accent_text);

                        let num_txt = match num {
                            Some(n) => widgets::format_num(n as u64),
                            None => "…".into(),
                        };
                        painter.text(
                            pos2(rect.left() + 16.0, rect.top() + 72.0),
                            Align2::LEFT_CENTER,
                            num_txt,
                            FontId::proportional(26.0),
                            p.text,
                        );
                        painter.text(
                            pos2(rect.left() + 16.0, rect.top() + 96.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(13.5),
                            p.text,
                        );
                        painter.text(
                            pos2(rect.left() + 16.0, rect.top() + 113.0),
                            Align2::LEFT_CENTER,
                            hint,
                            FontId::proportional(11.5),
                            p.text_subtle,
                        );
                        if resp.clicked() {
                            app.page = page;
                        }
                    }
                });
                ui.add_space(gap);
            }
        }

        // Skipped folders note
        if let Some(skipped) = app.results.skipped.clone() {
            if !skipped.is_empty() {
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                    icons::paint(ui.painter(), ir, Icon::Shield, p.text_subtle);
                    ui.label(
                        egui::RichText::new(format!("Skipped {} to keep them intact.", widgets::plural(skipped.len(), "app/project folder")))
                            .size(12.5)
                            .color(p.text_muted),
                    );
                    if widgets::button(ui, p, BtnKind::Subtle, None, "Show them", true).clicked() {
                        let shown: Vec<String> = skipped
                            .iter()
                            .take(25)
                            .map(|s| widgets::rel_path(s, app.folder.as_deref()).to_owned())
                            .collect();
                        let extra = if skipped.len() > 25 {
                            format!("\n…and {} more.", skipped.len() - 25)
                        } else {
                            String::new()
                        };
                        app.show_alert(
                            "Skipped app & project folders",
                            format!("These look like code projects or portable programs, so Declutter never entered them:\n\n{}{extra}", shown.join("\n")),
                            None,
                        );
                    }
                });
            }
        }

        // Safety trust footer on Home
        ui.add_space(16.0);
        ui.horizontal_wrapped(|ui| {
            for label in [
                "Preview before every change",
                "Recycle Bin only — never deletes",
                "Undo last sort",
                "100% offline & private",
            ] {
                widgets::badge(ui, p, label, p.surface_alt, p.text_muted);
            }
        });
    });
}
