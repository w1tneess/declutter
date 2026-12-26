use declutter_core::fmt::human_size;
use eframe::egui::{self, vec2, Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{DeclutterApp, Page, ScanStatus};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

use crate::theme::semibold;
use egui::{Color32, RichText};

fn folder_art(ui: &mut Ui) {
    let (area, _) = ui.allocate_exact_size(vec2(166.0, 100.0), Sense::hover());
    let painter = ui.painter();
    let at = |x, y| area.center() + vec2(x, y);
    let block = |x, y, w, h, radius: f32, color| {
        painter.rect_filled(Rect::from_center_size(at(x, y), vec2(w, h)), radius, color);
    };
    let blue = Color32::from_rgb(39, 90, 216);
    let sky = Color32::from_rgb(124, 195, 255);
    block(0., 40., 90., 8., 4., Color32::from_black_alpha(20));
    block(-31., -24., 46., 23., 7., blue);
    block(0., 5., 108., 67., 9., blue);
    block(2., -5., 86., 60., 6., sky);
    block(-3., -5., 76., 72., 5., Color32::WHITE);
    for (y, w) in [(-30., 31.), (-21., 54.), (-12., 48.)] {
        block(-30. + w / 2., y, w, 4., 2., Color32::from_rgb(182, 211, 255));
    }
    block(0., 17., 112., 50., 9., Color32::from_rgb(65, 144, 249));
    block(0., -6., 100., 3., 1., sky);
    for (i, w) in [27., 21., 14.].iter().enumerate() {
        block(-42. + w / 2., 7. + i as f32 * 8., *w, 4., 2., Color32::WHITE);
    }
    for (x, y, r, color) in [(63., -28., 10., sky), (-71., 5., 7., sky), (76., -11., 5., blue)] {
        painter.add(egui::Shape::convex_polygon(
            vec![at(x, y - r), at(x + r * 0.23, y), at(x, y + r), at(x - r * 0.23, y)],
            color,
            Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![at(x - r, y), at(x, y + r * 0.23), at(x + r, y), at(x, y - r * 0.23)],
            color,
            Stroke::NONE,
        ));
    }
}

fn shortcuts(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    ui.add_space(12.0);
    ui.label(RichText::new("Quick access").font(semibold(17.0)));
    ui.add_space(2.0);
    ui.columns(3, |cols| {
        for (col, (label, path, icon)) in cols.iter_mut().zip(
            [
                ("Downloads", &app.quick.downloads, Icon::Download),
                ("Desktop", &app.quick.desktop, Icon::Desktop),
                ("Documents", &app.quick.documents, Icon::Copy),
            ]
            .map(|(name, path, icon)| (name, path.clone(), icon)),
        ) {
            let enabled = !path.is_empty() && !app.is_working();
            let (r, resp) = col.allocate_exact_size(
                vec2(col.available_width(), 64.),
                if enabled { Sense::click() } else { Sense::hover() },
            );
            let hot = enabled && resp.hovered();
            let paint = col.painter();
            paint.rect_filled(r, 10., if hot { p.surface_hover } else { p.surface });
            paint.rect_stroke(
                r,
                10.,
                Stroke::new(1.0_f32, if hot { p.accent } else { p.border }),
                StrokeKind::Inside,
            );
            let center = r.left_center() + vec2(30., 0.);
            paint.rect_filled(Rect::from_center_size(center, vec2(34., 34.)), 9., p.accent_soft);
            icons::paint(
                paint,
                Rect::from_center_size(center, vec2(18., 18.)),
                icon,
                p.accent_text,
            );
            paint.text(
                r.left_center() + vec2(58., 0.),
                Align2::LEFT_CENTER,
                label,
                semibold(14.),
                if enabled { p.text } else { p.text_subtle },
            );
            widgets::focus_ring(col, p, &resp);
            if enabled
                && resp
                    .on_hover_text(&path)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
            {
                app.choose_folder(path, false);
            }
        }
    });
}

fn option(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    ui.horizontal(|ui| {
        let mut sim = app.settings.similar_images;
        if widgets::toggle_switch(ui, p, &mut sim).changed() {
            app.settings.similar_images = sim;
            app.save_settings(ui.ctx());
        }
        ui.label(RichText::new("Find similar images").font(semibold(14.)));
        ui.label(
            RichText::new("Include bursts, edits and resized copies")
                .size(13.)
                .color(p.text_muted),
        );
    });
}

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| content(app, ui));
}

fn content(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    let scanning = matches!(app.status, ScanStatus::Scanning | ScanStatus::Cancelling);
    let started =
        scanning || matches!(app.status, ScanStatus::Done | ScanStatus::Cancelled) || app.results.sort.is_some();
    let title = match app.status {
        ScanStatus::Done => "Scan results",
        ScanStatus::Scanning => "Scanning folder",
        ScanStatus::Cancelling => "Stopping scan",
        ScanStatus::Cancelled => "Scan stopped",
        _ => "Scan a folder",
    };
    widgets::screen_header(
        ui,
        p,
        title,
        if started {
            "Open a category to review files before making changes."
        } else {
            "Find duplicates, organize loose files and see what takes up space."
        },
        |_| {},
    );
    if let Some(folder) = app.folder.clone() {
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(28., 28.), Sense::hover());
                icons::paint(ui.painter(), r, Icon::Folder, p.accent);
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 220.);
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.add(egui::Label::new(RichText::new(widgets::base_name(&folder)).font(semibold(17.))).truncate());
                    ui.add(egui::Label::new(RichText::new(&folder).color(p.text_muted).size(13.)).truncate())
                        .on_hover_text(&folder);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, p, BtnKind::Secondary, None, "Change folder", !app.is_working()).clicked() {
                        app.pick_folder_dialog();
                    }
                    if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Open), "Open", true).clicked() {
                        app.reveal(&folder);
                    }
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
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
                ui.add_enabled_ui(!app.is_working(), |ui| option(app, ui));
            });
        });
    } else {
        let pad = ((ui.available_height() - 420.) / 2.).clamp(0., 54.);
        widgets::card_frame(p)
            .fill(p.accent_soft)
            .stroke(Stroke::new(1.0_f32, p.border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(pad);
                    folder_art(ui);
                    ui.label(RichText::new("Drop a folder here").font(semibold(22.)));
                    ui.label(RichText::new("Drag from File Explorer or browse your computer.").color(p.text_muted));
                    ui.add_space(6.);
                    if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Folder), "Choose folder", true).clicked() {
                        app.pick_folder_dialog();
                    }
                    ui.add_space(pad);
                });
            });
    }
    if !started {
        shortcuts(app, ui);
        ui.add_space(18.);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(17., 17.), Sense::hover());
            icons::paint(ui.painter(), r, Icon::Shield, p.success);
            ui.label(
                RichText::new("Scans run locally. Nothing moves or goes to the Recycle Bin until you confirm.")
                    .color(p.text_muted)
                    .size(13.),
            );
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

    // Scan categories
    if started {
        ui.add_space(16.0);
        let c = app.counts();
        let mut cards: Vec<(Page, Icon, &str, Option<usize>, String)> = vec![
            (
                Page::Sort,
                Icon::Sort,
                "Files to sort",
                c.sort,
                "Loose top-level files".into(),
            ),
            (
                Page::Duplicates,
                Icon::Copy,
                "Duplicates",
                c.duplicates,
                c.reclaim.map_or_else(
                    || "Exact copies and re-downloads".into(),
                    |b| format!("{} reclaimable", human_size(b as f64)),
                ),
            ),
        ];
        if app.settings.similar_images || app.results.similar.is_some() {
            cards.push((
                Page::Similar,
                Icon::Image,
                "Similar pictures",
                c.similar,
                "Side-by-side preview".into(),
            ));
        }
        cards.push((
            Page::LargeOld,
            Icon::Storage,
            "Large & old",
            c.large_old,
            "Includes likely leftovers".into(),
        ));
        cards.push((
            Page::Empty,
            Icon::Folder,
            "Empty folders",
            c.empty,
            "Deepest-first cleanup".into(),
        ));

        ui.add_space(8.);
        widgets::card_frame(p)
            .inner_margin(egui::Margin::symmetric(12, 4))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                for (i, (page, icon, title, num, hint)) in cards.into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 68.), Sense::click());
                    let paint = ui.painter();
                    if i > 0 {
                        paint.hline(r.x_range(), r.top(), Stroke::new(1.0_f32, p.border));
                    }
                    if resp.hovered() {
                        paint.rect_filled(r.shrink(2.), 8., p.surface_hover);
                    }
                    widgets::focus_ring(ui, p, &resp);
                    let center = r.left_center() + vec2(27., 0.);
                    paint.rect_filled(Rect::from_center_size(center, vec2(36., 36.)), 9., p.accent_soft);
                    icons::paint(
                        paint,
                        Rect::from_center_size(center, vec2(18., 18.)),
                        icon,
                        p.accent_text,
                    );
                    paint.text(
                        r.left_center() + vec2(60., -10.),
                        Align2::LEFT_CENTER,
                        title,
                        semibold(15.),
                        p.text,
                    );
                    paint.text(
                        r.left_center() + vec2(60., 11.),
                        Align2::LEFT_CENTER,
                        hint,
                        FontId::proportional(13.),
                        p.text_muted,
                    );
                    let count = num.map_or_else(
                        || if scanning { "…" } else { "—" }.to_string(),
                        |n| widgets::format_num(n as u64),
                    );
                    paint.text(
                        r.right_center() - vec2(44., 0.),
                        Align2::RIGHT_CENTER,
                        count,
                        semibold(20.),
                        p.text,
                    );
                    let tip = r.right_center() - vec2(14., 0.);
                    paint.line(
                        vec![tip - vec2(5., 5.), tip, tip + vec2(-5., 5.)],
                        Stroke::new(1.6_f32, p.text_subtle),
                    );
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.page = page;
                    }
                }
            });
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
}
