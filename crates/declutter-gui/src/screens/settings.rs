use declutter_core::fmt::human_size;
use declutter_core::model::{Preset, PresetRule};
use eframe::egui::{self, Ui};

use crate::app::{ConfirmAction, DeclutterApp, DraftRule, PendingConfirm, PresetDraft};
use crate::icons::{self, Icon};
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut DeclutterApp, ui: &mut Ui) {
    let p = app.palette;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        widgets::screen_header(
            ui,
            p,
            "Settings",
            "Every change saves locally to %LOCALAPPDATA%\\Declutter. Zero telemetry, zero network.",
            |_ui| {},
        );

        let max_w = ui.available_width().min(820.0);
        ui.set_max_width(max_w);

        // Appearance
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Appearance").size(15.5).strong().color(p.text));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Theme:").color(p.text_muted));
                for (val, label) in [("system", "System"), ("light", "Light"), ("dark", "Dark")] {
                    let active = app.settings.theme == val;
                    if widgets::button(
                        ui,
                        p,
                        if active { BtnKind::Primary } else { BtnKind::Secondary },
                        None,
                        label,
                        true,
                    )
                    .clicked()
                    {
                        app.settings.theme = val.to_owned();
                        app.save_settings(ui.ctx());
                    }
                }
            });
        });

        ui.add_space(12.0);

        // Start-up, Reminder & Explorer integration
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Start-up & Windows integration").size(15.5).strong().color(p.text));
            ui.add_space(8.0);

            let mut reopen = app.settings.remember_last_folder;
            let reopen_resp = ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Reopen last folder at start").color(p.text));
                    ui.label(
                        egui::RichText::new("Selects it automatically (does not scan until you click Scan).")
                            .size(12.0)
                            .color(p.text_subtle),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    widgets::toggle_switch(ui, p, &mut reopen)
                })
                .inner
            });
            if reopen_resp.inner.changed() {
                app.settings.remember_last_folder = reopen;
                app.save_settings(ui.ctx());
            }

            ui.add_space(6.0);
            let mut rem_on = app.reminder.enabled;
            let rem_desc = match (&app.reminder.enabled, &app.reminder.next_run) {
                (true, Some(next)) => format!("Scan-only weekly notification (Mondays 09:00). Next check: {next}."),
                _ => "Scan-only weekly Task Scheduler check. Never moves or deletes anything.".into(),
            };
            let rem_resp = ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Weekly reminder").color(p.text));
                    ui.label(egui::RichText::new(rem_desc).size(12.0).color(p.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    widgets::toggle_switch(ui, p, &mut rem_on)
                })
                .inner
            });
            if rem_resp.inner.changed() {
                let res = if rem_on {
                    app.backend.reminder_enable()
                } else {
                    app.backend.reminder_disable()
                };
                match res {
                    Ok(status) => {
                        app.reminder = status;
                        app.toast(if rem_on { "Weekly reminder turned on." } else { "Weekly reminder turned off." }, false);
                    }
                    Err(e) => app.toast(e, true),
                }
            }

            ui.add_space(6.0);
            let mut cm_on = app.ctx_menu_on;
            let cm_resp = ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Right-click \"Tidy with Declutter\"").color(p.text));
                    ui.label(egui::RichText::new("Adds a per-user Explorer folder menu entry (no admin rights needed).").size(12.0).color(p.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    widgets::toggle_switch(ui, p, &mut cm_on)
                })
                .inner
            });
            if cm_resp.inner.changed() {
                let res = if cm_on {
                    app.backend.context_menu_enable()
                } else {
                    app.backend.context_menu_disable()
                };
                match res {
                    Ok(on) => {
                        app.ctx_menu_on = on;
                        app.toast(if on { "Added Explorer context menu." } else { "Removed Explorer context menu." }, false);
                    }
                    Err(e) => app.toast(e, true),
                }
            }
        });

        ui.add_space(12.0);

        // Scanning defaults
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Scanning defaults").size(15.5).strong().color(p.text));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Grace period (hrs):").color(p.text_muted));
                let mut hrs = app.settings.recent_hours;
                if ui.add(egui::DragValue::new(&mut hrs).range(0..=72).speed(0.5)).changed() {
                    app.settings.recent_hours = hrs;
                    app.save_settings(ui.ctx());
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Large files > (MB):").color(p.text_muted));
                let mut mb = app.settings.min_mb;
                if ui.add(egui::DragValue::new(&mut mb).range(0.0..=1_048_576.0).speed(1.0)).changed() {
                    app.settings.min_mb = mb;
                    app.save_settings(ui.ctx());
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Old files > (days):").color(p.text_muted));
                let mut days = app.settings.older_days;
                if ui.add(egui::DragValue::new(&mut days).range(0..=36_500).speed(1.0)).changed() {
                    app.settings.older_days = days;
                    app.save_settings(ui.ctx());
                }
            });
        });

        ui.add_space(12.0);

        // Never touch (BOTH folder AND file pinning!)
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Never touch (pinned)").size(15.5).strong().color(p.text));
                    ui.label(egui::RichText::new("Pinned files and folders are skipped by every scan and never moved or recycled.").size(12.0).color(p.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Plus), "Add folder…", true).clicked() {
                        if let Some(dir) = rfd::FileDialog::new().set_title("Pin a folder").pick_folder() {
                            app.pin_path(&dir.to_string_lossy());
                        }
                    }
                    if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Plus), "Add file…", true).clicked() {
                        if let Some(file) = rfd::FileDialog::new().set_title("Pin a file").pick_file() {
                            app.pin_path(&file.to_string_lossy());
                        }
                    }
                });
            });
            ui.add_space(8.0);
            if app.settings.pins.is_empty() {
                ui.label(egui::RichText::new("Nothing pinned yet.").size(12.5).color(p.text_subtle));
            } else {
                let mut remove_pin: Option<String> = None;
                for pin in &app.settings.pins {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                        icons::paint(ui.painter(), ir, Icon::Pin, p.accent);
                        ui.label(egui::RichText::new(pin).monospace().size(12.0).color(p.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Close), "Remove", true).clicked() {
                                remove_pin = Some(pin.clone());
                            }
                        });
                    });
                }
                if let Some(rp) = remove_pin {
                    match app.backend.remove_pin(&rp) {
                        Ok(saved) => {
                            app.settings = saved;
                            app.toast("Unpinned item.", false);
                        }
                        Err(e) => app.toast(e, true),
                    }
                }
            }
        });

        ui.add_space(12.0);

        // Sort presets + FIXED editor
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Sort presets").size(15.5).strong().color(p.text));
                    ui.label(egui::RichText::new("Custom extension rules. Pick your active preset on the Sort tab.").size(12.0).color(p.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Plus), "New preset", true).clicked() {
                        app.preset_draft = Some(PresetDraft {
                            id: String::new(),
                            name: String::new(),
                            rules: vec![DraftRule {
                                folder: String::new(),
                                extensions: Vec::new(),
                                add_buf: String::new(),
                            }],
                            error: None,
                        });
                    }
                });
            });

            let mut preset_to_save: Option<Preset> = None;
            let mut cancel_preset = false;
            if let Some(ref mut draft) = app.preset_draft {
                ui.add_space(10.0);
                let mut save = false;
                widgets::subtle_card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Name:").color(p.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut draft.name).hint_text("e.g. Invoices & Receipts").desired_width(240.0));
                    });
                    ui.add_space(6.0);
                    let mut remove_idx = None;
                    let can_remove_rule = draft.rules.len() > 1;
                    for (ri, rule) in draft.rules.iter_mut().enumerate() {
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("Rule {} folder:", ri + 1)).color(p.text_muted));
                            ui.add(egui::TextEdit::singleline(&mut rule.folder).hint_text("e.g. Work/Invoices").desired_width(200.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if can_remove_rule && widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Close), "Remove rule", true).clicked() {
                                    remove_idx = Some(ri);
                                }
                            });
                        });
                        ui.horizontal_wrapped(|ui| {
                            let mut rm_ext = None;
                            for ext in &rule.extensions {
                                if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Close), ext, true).clicked() {
                                    rm_ext = Some(ext.clone());
                                }
                            }
                            if let Some(re) = rm_ext {
                                rule.extensions.retain(|x| x != &re);
                            }
                        });
                        ui.horizontal(|ui| {
                            let te = ui.add(
                                egui::TextEdit::singleline(&mut rule.add_buf)
                                    .hint_text("Add extensions: .pdf, .docx")
                                    .desired_width(220.0),
                            );
                            let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if enter || widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Plus), "Add", true).clicked() {
                                commit_exts(rule);
                            }
                        });
                    }
                    if let Some(ri) = remove_idx {
                        draft.rules.remove(ri);
                    }
                    ui.add_space(6.0);
                    if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Plus), "Add rule", true).clicked() {
                        draft.rules.push(DraftRule {
                            folder: String::new(),
                            extensions: Vec::new(),
                            add_buf: String::new(),
                        });
                    }
                    if let Some(ref err) = draft.error {
                        ui.label(egui::RichText::new(err).size(12.5).color(p.danger_text));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if widgets::button(ui, p, BtnKind::Primary, Some(Icon::Check), "Save preset", true).clicked() {
                            save = true;
                        }
                        if widgets::button(ui, p, BtnKind::Secondary, None, "Cancel", true).clicked() {
                            cancel_preset = true;
                        }
                    });
                });

                if save {
                    // Auto-commit any extensions still typed in the add boxes!
                    for rule in &mut draft.rules {
                        commit_exts(rule);
                    }
                    preset_to_save = Some(Preset {
                        id: draft.id.clone(), // core auto-generates valid slug ID if empty!
                        name: draft.name.clone(),
                        builtin: false,
                        rules: draft
                            .rules
                            .iter()
                            .map(|r| PresetRule {
                                folder: r.folder.clone(),
                                extensions: r.extensions.clone(),
                            })
                            .collect(),
                    });
                }
            }
            if let Some(preset) = preset_to_save {
                match app.backend.save_preset(&preset) {
                    Ok(list) => {
                        app.presets = list;
                        app.toast(format!("Saved preset \"{}\".", preset.name.trim()), false);
                        app.preset_draft = None;
                    }
                    Err(e) => {
                        if let Some(ref mut d) = app.preset_draft {
                            d.error = Some(e);
                        }
                    }
                }
            } else if cancel_preset {
                app.preset_draft = None;
            }

            ui.add_space(8.0);
            let mut copy_src: Option<Preset> = None;
            let mut edit_src: Option<Preset> = None;
            let mut del_src: Option<Preset> = None;
            for pr in &app.presets {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&pr.name).strong().color(p.text));
                    if pr.builtin {
                        widgets::badge(ui, p, "Built-in", p.accent_soft, p.accent_text);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if pr.builtin {
                            if widgets::button(ui, p, BtnKind::Subtle, None, "Make a copy", true).clicked() {
                                copy_src = Some(pr.clone());
                            }
                        } else {
                            if widgets::button(ui, p, BtnKind::Subtle, None, "Delete", true).clicked() {
                                del_src = Some(pr.clone());
                            }
                            if widgets::button(ui, p, BtnKind::Subtle, None, "Edit", true).clicked() {
                                edit_src = Some(pr.clone());
                            }
                        }
                    });
                });
                let summary: Vec<String> = pr
                    .rules
                    .iter()
                    .map(|r| format!("{}: {}", r.folder, r.extensions.join(" ")))
                    .collect();
                ui.label(egui::RichText::new(summary.join("  ·  ")).size(11.5).color(p.text_subtle));
            }
            if let Some(src) = copy_src {
                app.preset_draft = Some(draft_from_preset(&src, true));
            }
            if let Some(src) = edit_src {
                app.preset_draft = Some(draft_from_preset(&src, false));
            }
            if let Some(src) = del_src {
                app.confirm = Some(PendingConfirm {
                    title: "Delete preset?".into(),
                    body: format!("Delete the preset \"{}\"? Your files are not affected.", src.name),
                    confirm_label: "Delete preset".into(),
                    danger: true,
                    on_confirm: ConfirmAction::DeletePreset(src.id),
                });
            }
        });

        ui.add_space(12.0);

        // Space & Recycle Bin
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Space & Recycle Bin").size(15.5).strong().color(p.text));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let since = app.freed.since.as_deref().map(|s| format!(" since {s}")).unwrap_or_default();
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Space reclaimed with Declutter").color(p.text));
                    ui.label(
                        egui::RichText::new(format!("{} in {}{since}. Counted on this PC only.", human_size(app.freed.bytes as f64), widgets::plural(app.freed.files as usize, "item")))
                            .size(12.0)
                            .color(p.text_subtle),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, p, BtnKind::Secondary, None, "Reset", true).clicked() {
                        app.confirm = Some(PendingConfirm {
                            title: "Reset tally?".into(),
                            body: "Reset the space reclaimed counter back to zero?".into(),
                            confirm_label: "Reset".into(),
                            danger: false,
                            on_confirm: ConfirmAction::ResetSpaceFreed,
                        });
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let bin_desc = match &app.bin {
                    Some(b) => format!("Holds {} in {}.", human_size(b.bytes as f64), widgets::plural(b.items as usize, "item")),
                    None => "Recycle Bin totals unavailable.".into(),
                };
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Windows Recycle Bin").color(p.text));
                    ui.label(egui::RichText::new(bin_desc).size(12.0).color(p.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Open), "Open Recycle Bin", true).clicked() {
                        if let Err(e) = app.backend.open_recycle_bin() {
                            app.toast(e, true);
                        }
                    }
                    if widgets::button(ui, p, BtnKind::Subtle, Some(Icon::Refresh), "Refresh", true).clicked() {
                        app.bin = app.backend.bin_info().ok();
                    }
                });
            });
        });

        ui.add_space(12.0);

        // Diagnostics & About
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(format!("About Declutter {}", app.version)).size(15.5).strong().color(p.text));
            ui.label(
                egui::RichText::new("Pure Rust native Windows desktop app. MIT License. Local rotating log holds counts and errors only — never file contents, never sent anywhere.")
                    .size(12.5)
                    .color(p.text_muted),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Open), "Open log folder", true).clicked() {
                    if let Err(e) = app.backend.open_log_folder() {
                        app.toast(e, true);
                    }
                }
                if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Copy), "Copy diagnostics", true).clicked() {
                    let report = app.backend.diagnostics_report();
                    ui.ctx().copy_text(report);
                    app.toast("Copied diagnostics report to clipboard.", false);
                }
            });
        });
    });
}

fn commit_exts(rule: &mut DraftRule) {
    let raw = std::mem::take(&mut rule.add_buf);
    for token in raw.split([',', ' ', ';', '\t']) {
        let t = token.trim().to_ascii_lowercase();
        if t.is_empty() {
            continue;
        }
        let ext = if t.starts_with('.') { t } else { format!(".{t}") };
        if !rule.extensions.contains(&ext) {
            rule.extensions.push(ext);
        }
    }
}

fn draft_from_preset(p: &Preset, is_copy: bool) -> PresetDraft {
    PresetDraft {
        id: if is_copy { String::new() } else { p.id.clone() },
        name: if is_copy { format!("{} (copy)", p.name) } else { p.name.clone() },
        rules: p
            .rules
            .iter()
            .map(|r| DraftRule {
                folder: r.folder.clone(),
                extensions: r.extensions.clone(),
                add_buf: String::new(),
            })
            .collect(),
        error: None,
    }
}
