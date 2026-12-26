//! Application state, background scan/action orchestration, keyboard shortcuts, dialogs, and toasts.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use declutter_app::App;
use declutter_core::fmt::human_size;
use declutter_core::model::{
    ActionResult, BinInfo, Breakdown, DupGroup, ExportPayload, FileRef, Leftover, Move, Preset,
    Progress, QuickFolders, Redownload, ReminderStatus, ScanEvent, ScanOptions, Settings,
    SimilarGroup, SortPlan, SpaceFreed, UndoInfo,
};
use eframe::egui::{self, CornerRadius, Margin, Stroke, StrokeKind};

use crate::icons::{self, Icon};
use crate::screens;
use crate::theme::{self, Palette};
use crate::thumbs::ThumbCache;
use crate::widgets::{self, BtnKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Sort,
    Duplicates,
    Similar,
    LargeOld,
    Empty,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeOldView {
    Files,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanStatus {
    Idle,
    Scanning,
    Cancelling,
    Done,
    Cancelled,
    Error,
}

#[derive(Default)]
pub struct Results {
    pub skipped: Option<Vec<String>>,
    pub sort: Option<SortPlan>,
    pub large_old: Option<Vec<FileRef>>,
    pub leftovers: Option<Vec<Leftover>>,
    pub breakdown: Option<Breakdown>,
    pub empty_dirs: Option<Vec<String>>,
    pub duplicates: Option<Vec<DupGroup>>,
    pub redownloads: Option<Vec<Redownload>>,
    pub similar: Option<Vec<SimilarGroup>>,
}

pub enum ActionKind {
    Sort { moves: Vec<Move>, recent_hours: u32 },
    Undo,
    TrashPaths { paths: Vec<String> },
    TrashEmpty { paths: Vec<String> },
    TrashDuplicates { removals: Vec<Vec<String>>, redownloads: Vec<Redownload> },
    TrashSimilar { removals: Vec<Vec<String>> },
}

pub struct PendingConfirm {
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub danger: bool,
    pub on_confirm: ConfirmAction,
}

pub enum ConfirmAction {
    Run(ActionKind),
    DeletePreset(String),
    ResetSpaceFreed,
}

pub struct AlertModal {
    pub title: String,
    pub body: String,
    pub reveal_path: Option<String>,
}

pub struct ToastMsg {
    pub text: String,
    pub expires_at: Instant,
    pub is_error: bool,
}

pub struct PresetDraft {
    pub id: String,
    pub name: String,
    pub rules: Vec<DraftRule>,
    pub error: Option<String>,
}

pub struct DraftRule {
    pub folder: String,
    pub extensions: Vec<String>,
    pub add_buf: String,
}

pub struct Counts {
    pub sort: Option<usize>,
    pub duplicates: Option<usize>,
    pub similar: Option<usize>,
    pub large_old: Option<usize>,
    pub empty: Option<usize>,
    pub reclaim: Option<u64>,
}

struct JobDone {
    label: String,
    result: Result<ActionResult, String>,
    rescan: bool,
}

pub struct DeclutterApp {
    pub backend: Arc<App>,
    pub palette: Palette,
    pub page: Page,
    pub version: String,
    logo: egui::TextureHandle,
    pub quick: QuickFolders,
    pub settings: Settings,
    pub presets: Vec<Preset>,
    pub undo: Option<UndoInfo>,
    pub freed: SpaceFreed,
    pub bin: Option<BinInfo>,
    pub reminder: ReminderStatus,
    pub ctx_menu_on: bool,

    pub folder: Option<String>,
    pub status: ScanStatus,
    pub progress: Option<Progress>,
    pub message: String,
    pub results: Results,

    pub scan_id: Option<u64>,
    pub scan_rx: Option<Receiver<ScanEvent>>,
    job_rx: Option<Receiver<JobDone>>,
    pub busy: bool,

    // Per-tab filters
    pub sort_filter: String,
    pub dup_filter: String,
    pub sim_filter: String,
    pub large_filter: String,
    pub empty_filter: String,
    pub focus_filter: bool,

    // Per-tab selections (path -> selected)
    pub sort_sel: HashSet<String>,
    pub dup_sel: HashSet<String>,
    pub dup_keep: HashSet<String>,
    pub redl_sel: HashSet<String>,
    pub sim_sel: HashSet<String>,
    pub large_sel: HashSet<String>,
    pub empty_sel: HashSet<String>,

    // Per-tab preview selection
    pub dup_active: Option<String>,
    pub sim_active_group: Option<usize>,
    pub sim_active_file: Option<String>,
    pub large_view: LargeOldView,

    // Modals & toasts
    pub confirm: Option<PendingConfirm>,
    pub alert: Option<AlertModal>,
    pub toasts: Vec<ToastMsg>,
    pub preset_draft: Option<PresetDraft>,
    pub thumbs: ThumbCache,
    last_theme_check: Instant,
    applied_theme: String,
}

impl DeclutterApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        backend: Arc<App>,
        initial_folder: Option<String>,
    ) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let settings = backend.get_settings();
        let palette = Palette::for_setting(&settings.theme);
        theme::apply_palette(&cc.egui_ctx, palette);

        let version = backend.app_info().version;
        let quick = backend.quick_folders();
        let presets = backend.list_presets();
        let undo = backend.peek_undo();
        let freed = backend.space_freed();
        let bin = backend.bin_info().ok();
        let reminder = backend.reminder_status();
        let ctx_menu_on = backend.context_menu_status();

        let image = image::load_from_memory(include_bytes!("../../../assets/icon-512.png"))
            .expect("embedded Declutter logo")
            .into_rgba8();
        let logo = cc.egui_ctx.load_texture(
            "declutter-logo",
            egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], &image),
            egui::TextureOptions::LINEAR,
        );
        let mut this = Self {
            logo,
            backend,
            palette,
            page: Page::Home,
            version,
            quick,
            applied_theme: settings.theme.clone(),
            settings,
            presets,
            undo,
            freed,
            bin,
            reminder,
            ctx_menu_on,
            folder: None,
            status: ScanStatus::Idle,
            progress: None,
            message: "Ready".into(),
            results: Results::default(),
            scan_id: None,
            scan_rx: None,
            job_rx: None,
            busy: false,
            sort_filter: String::new(),
            dup_filter: String::new(),
            sim_filter: String::new(),
            large_filter: String::new(),
            empty_filter: String::new(),
            focus_filter: false,
            sort_sel: HashSet::new(),
            dup_sel: HashSet::new(),
            dup_keep: HashSet::new(),
            redl_sel: HashSet::new(),
            sim_sel: HashSet::new(),
            large_sel: HashSet::new(),
            empty_sel: HashSet::new(),
            dup_active: None,
            sim_active_group: None,
            sim_active_file: None,
            large_view: LargeOldView::Files,
            preset_draft: None,
            confirm: None,
            alert: None,
            toasts: Vec::new(),
            thumbs: ThumbCache::default(),
            last_theme_check: Instant::now(),
        };

        if let Some(p) = initial_folder {
            this.choose_folder(p, false);
        } else if this.settings.remember_last_folder {
            if let Some(last) = this.settings.last_folder.clone() {
                this.choose_folder(last, true);
            }
        }
        this
    }

    pub fn is_working(&self) -> bool {
        self.busy || matches!(self.status, ScanStatus::Scanning | ScanStatus::Cancelling)
    }

    pub fn now_unix(&self) -> f64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn toast(&mut self, text: impl Into<String>, is_error: bool) {
        let now = Instant::now();
        self.toasts.retain(|t| t.expires_at > now);
        if self.toasts.len() >= 3 {
            self.toasts.remove(0);
        }
        self.toasts.push(ToastMsg {
            text: text.into(),
            expires_at: now + Duration::from_secs(if is_error { 6 } else { 4 }),
            is_error,
        });
    }

    pub fn show_alert(&mut self, title: impl Into<String>, body: impl Into<String>, reveal_path: Option<String>) {
        self.alert = Some(AlertModal {
            title: title.into(),
            body: body.into(),
            reveal_path,
        });
    }

    pub fn refresh_meta(&mut self) {
        self.undo = self.backend.peek_undo();
        self.freed = self.backend.space_freed();
        self.bin = self.backend.bin_info().ok();
        self.reminder = self.backend.reminder_status();
        self.ctx_menu_on = self.backend.context_menu_status();
        self.presets = self.backend.list_presets();
    }

    pub fn save_settings(&mut self, ctx: &egui::Context) {
        match self.backend.save_settings(&self.settings) {
            Ok(saved) => {
                self.settings = saved;
                self.sync_theme(ctx);
            }
            Err(e) => self.toast(e, true),
        }
    }

    pub fn sync_theme(&mut self, ctx: &egui::Context) {
        let p = Palette::for_setting(&self.settings.theme);
        if p.dark != self.palette.dark || self.applied_theme != self.settings.theme {
            self.palette = p;
            self.applied_theme = self.settings.theme.clone();
            theme::apply_palette(ctx, p);
        }
    }

    pub fn choose_folder(&mut self, path: String, quiet: bool) {
        if self.is_working() {
            self.toast("Please wait for the current job to finish (or press Cancel).", false);
            return;
        }
        let check = self.backend.check_folder(&path);
        if !check.ok {
            if !quiet {
                self.show_alert("Can't use this folder", check.reason, None);
            }
            return;
        }
        self.folder = Some(path.clone());
        self.results = Results::default();
        self.clear_selections();
        self.status = ScanStatus::Idle;
        self.progress = None;
        self.message = "Ready to scan".into();
        // Always record last_folder so the weekly reminder works even if reopen-on-start is off.
        if let Ok(saved) = self.backend.record_last_folder(&path) {
            self.settings = saved;
        }
    }

    pub fn pick_folder_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().set_title("Choose a folder to tidy").pick_folder() {
            self.choose_folder(p.to_string_lossy().into_owned(), false);
        }
    }

    fn clear_selections(&mut self) {
        self.sort_sel.clear();
        self.dup_sel.clear();
        self.dup_keep.clear();
        self.redl_sel.clear();
        self.sim_sel.clear();
        self.large_sel.clear();
        self.empty_sel.clear();
        self.dup_active = None;
        self.sim_active_group = None;
        self.sim_active_file = None;
    }

    pub fn start_scan(&mut self, ctx: &egui::Context) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        if self.is_working() {
            return;
        }
        self.results = Results::default();
        self.clear_selections();
        self.status = ScanStatus::Scanning;
        self.progress = None;
        self.message = "Reading the folder…".into();

        let (tx, rx) = mpsc::channel();
        let egui_ctx = ctx.clone();
        let emit = Arc::new(move |ev: ScanEvent| {
            let _ = tx.send(ev);
            egui_ctx.request_repaint();
        });
        let opts = ScanOptions {
            min_mb: self.settings.min_mb,
            older_days: self.settings.older_days,
            recent_hours: self.settings.recent_hours,
            similar_images: self.settings.similar_images,
            ignore: self.settings.pins.clone(),
            preset_id: self.settings.active_preset.clone(),
        };
        let id = self.backend.start_scan(folder, opts, emit);
        self.scan_id = Some(id);
        self.scan_rx = Some(rx);
    }

    pub fn cancel_scan(&mut self) {
        if let Some(id) = self.scan_id {
            self.backend.cancel_scan(id);
            self.status = ScanStatus::Cancelling;
            self.message = "Cancelling…".into();
        }
    }

    pub fn request_action(&mut self, title: &str, body: String, confirm_label: &str, danger: bool, action: ActionKind) {
        if self.is_working() {
            self.toast("Wait for the current operation to finish.", false);
            return;
        }
        self.confirm = Some(PendingConfirm {
            title: title.to_owned(),
            body,
            confirm_label: confirm_label.to_owned(),
            danger,
            on_confirm: ConfirmAction::Run(action),
        });
    }

    fn execute_action(&mut self, ctx: &egui::Context, action: ActionKind) {
        let root = self.folder.clone();
        let backend = self.backend.clone();
        let (tx, rx) = mpsc::channel();
        let egui_ctx = ctx.clone();
        self.busy = true;
        self.message = "Working…".into();
        self.job_rx = Some(rx);

        thread::spawn(move || {
            let (label, res, rescan) = match action {
                ActionKind::Sort { moves, recent_hours } => {
                    let r = root
                        .ok_or_else(|| "No folder selected.".into())
                        .and_then(|rt| backend.apply_sort(&rt, &moves, recent_hours));
                    ("Moved".to_owned(), r, true)
                }
                ActionKind::Undo => {
                    let r = Ok(backend.undo_last_sort());
                    ("Restored".to_owned(), r, root.is_some())
                }
                ActionKind::TrashPaths { paths } => {
                    let r = root
                        .ok_or_else(|| "No folder selected.".into())
                        .and_then(|rt| backend.trash_paths(&rt, &paths));
                    ("Sent to Recycle Bin:".to_owned(), r, true)
                }
                ActionKind::TrashEmpty { paths } => {
                    let r = root
                        .ok_or_else(|| "No folder selected.".into())
                        .and_then(|rt| backend.trash_empty_dirs(&rt, &paths));
                    ("Sent empty folders to Recycle Bin:".to_owned(), r, true)
                }
                ActionKind::TrashDuplicates { removals, redownloads } => {
                    let r = root.ok_or_else(|| "No folder selected.".into()).and_then(|rt| {
                        let a = if removals.is_empty() {
                            ActionResult { count: 0, errors: vec![] }
                        } else {
                            backend.trash_duplicates(&rt, &removals)?
                        };
                        let flat: Vec<String> = removals.into_iter().flatten().collect();
                        let b = if redownloads.is_empty() {
                            ActionResult { count: 0, errors: vec![] }
                        } else {
                            backend.trash_redownloads(&rt, &redownloads, &flat)?
                        };
                        let mut errors = a.errors;
                        errors.extend(b.errors);
                        Ok(ActionResult {
                            count: a.count + b.count,
                            errors,
                        })
                    });
                    ("Sent to Recycle Bin:".to_owned(), r, true)
                }
                ActionKind::TrashSimilar { removals } => {
                    let r = root
                        .ok_or_else(|| "No folder selected.".into())
                        .and_then(|rt| backend.trash_similar(&rt, &removals));
                    ("Sent to Recycle Bin:".to_owned(), r, true)
                }
            };
            let _ = tx.send(JobDone {
                label,
                result: res,
                rescan,
            });
            egui_ctx.request_repaint();
        });
    }

    pub fn pin_path(&mut self, path: &str) {
        match self.backend.add_pin(path) {
            Ok(saved) => {
                self.settings = saved;
                // Remove from active selections immediately.
                let low = path.trim_end_matches(['\\', '/']).to_lowercase();
                let is_p = |p: &String| {
                    let pl = p.to_lowercase();
                    pl == low || pl.starts_with(&format!("{low}\\"))
                };
                self.sort_sel.retain(|p| !is_p(p));
                self.dup_sel.retain(|p| !is_p(p));
                self.redl_sel.retain(|p| !is_p(p));
                self.sim_sel.retain(|p| !is_p(p));
                self.large_sel.retain(|p| !is_p(p));
                self.empty_sel.retain(|p| !is_p(p));
                self.toast(format!("Pinned {} to Never touch.", widgets::base_name(path)), false);
            }
            Err(e) => self.toast(e, true),
        }
    }

    pub fn is_pinned_str(&self, path: &str) -> bool {
        let p = path.replace('/', "\\").trim_end_matches('\\').to_lowercase();
        self.settings.pins.iter().any(|k| {
            let k = k.replace('/', "\\").trim_end_matches('\\').to_lowercase();
            !k.is_empty() && (p == k || p.starts_with(&format!("{k}\\")))
        })
    }

    pub fn reveal(&mut self, path: &str) {
        if let Err(e) = self.backend.reveal_in_explorer(path) {
            self.toast(e, true);
        }
    }

    pub fn export_csv(&mut self, default_name: &str, payload: ExportPayload) {
        if let Some(p) = rfd::FileDialog::new()
            .set_title("Export CSV")
            .set_file_name(format!("declutter-{default_name}.csv"))
            .add_filter("CSV files", &["csv"])
            .save_file()
        {
            match self.backend.export_csv(&p.to_string_lossy(), &payload) {
                Ok(()) => self.toast(
                    format!("Saved {}.", widgets::base_name(&p.to_string_lossy())),
                    false,
                ),
                Err(e) => self.show_alert("Couldn't save the file", e, None),
            }
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        let mut scan_done = false;
        if let Some(rx) = &self.scan_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    ScanEvent::Progress { progress } => {
                        if self.status == ScanStatus::Scanning {
                            self.message = progress.label.clone();
                        }
                        self.progress = Some(progress);
                    }
                    ScanEvent::Skipped { folders } => self.results.skipped = Some(folders),
                    ScanEvent::Sort { plan } => {
                        self.sort_sel = plan.moves.iter().map(|m| m.src.clone()).collect();
                        self.results.sort = Some(plan);
                    }
                    ScanEvent::LargeOld { files } => self.results.large_old = Some(files),
                    ScanEvent::Leftovers { items } => self.results.leftovers = Some(items),
                    ScanEvent::Breakdown { breakdown } => self.results.breakdown = Some(breakdown),
                    ScanEvent::EmptyDirs { dirs } => {
                        self.empty_sel = dirs.iter().cloned().collect();
                        self.results.empty_dirs = Some(dirs);
                    }
                    ScanEvent::Duplicates { groups } => {
                        self.dup_keep = groups
                            .iter()
                            .filter_map(|g| g.files.first().map(|f| f.path.clone()))
                            .collect();
                        if self.dup_active.is_none() {
                            self.dup_active = groups
                                .first()
                                .and_then(|g| g.files.first().map(|f| f.path.clone()));
                        }
                        self.results.duplicates = Some(groups);
                    }
                    ScanEvent::Redownloads { pairs } => self.results.redownloads = Some(pairs),
                    ScanEvent::Similar { groups } => {
                        if self.sim_active_group.is_none() && !groups.is_empty() {
                            self.sim_active_group = Some(0);
                            self.sim_active_file = groups[0].files.get(1).or_else(|| groups[0].files.first()).map(|f| f.path.clone());
                        }
                        self.results.similar = Some(groups);
                    }
                    ScanEvent::Done { cancelled, took_ms } => {
                        self.progress = None;
                        self.status = if cancelled { ScanStatus::Cancelled } else { ScanStatus::Done };
                        self.message = if cancelled {
                            "Cancelled. Nothing was changed.".into()
                        } else {
                            let secs = took_ms as f64 / 1000.0;
                            format!("Scan finished in {secs:.1}s. Review results on Home.")
                        };
                        scan_done = true;
                    }
                    ScanEvent::Error { message } => {
                        self.progress = None;
                        self.status = ScanStatus::Error;
                        self.message = message;
                        scan_done = true;
                    }
                }
            }
        }
        if scan_done {
            self.scan_rx = None;
            self.scan_id = None;
        }

        let mut job_finished = None;
        if let Some(rx) = &self.job_rx {
            if let Ok(done) = rx.try_recv() {
                job_finished = Some(done);
            }
        }
        if let Some(done) = job_finished {
            self.job_rx = None;
            self.busy = false;
            match done.result {
                Ok(r) => {
                    let msg = format!("{} {}.", done.label, widgets::plural(r.count as usize, "item"));
                    if r.errors.is_empty() {
                        self.toast(msg, false);
                    } else {
                        let shown: Vec<&str> = r.errors.iter().take(10).map(String::as_str).collect();
                        let extra = if r.errors.len() > 10 {
                            format!("\n…and {} more.", r.errors.len() - 10)
                        } else {
                            String::new()
                        };
                        self.show_alert(
                            "Done, with some problems",
                            format!("{msg}\n\n{}\n{extra}", shown.join("\n")),
                            None,
                        );
                    }
                }
                Err(e) => self.show_alert("Something went wrong", e, None),
            }
            self.refresh_meta();
            if done.rescan && self.folder.is_some() {
                self.start_scan(ctx);
            }
        }

        let now = Instant::now();
        self.toasts.retain(|t| t.expires_at > now);
        if self.settings.theme == "system" && self.last_theme_check.elapsed() > Duration::from_secs(3) {
            self.last_theme_check = now;
            self.sync_theme(ctx);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(first) = dropped.into_iter().next() {
            if let Some(p) = first.path {
                if p.is_dir() {
                    self.choose_folder(p.to_string_lossy().into_owned(), false);
                } else if let Some(parent) = p.parent() {
                    self.choose_folder(parent.to_string_lossy().into_owned(), false);
                    self.toast("Opened the dropped file's parent folder.", false);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.confirm.is_some() || self.alert.is_some() {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.confirm = None;
                self.alert = None;
            }
            return;
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        let (ctrl, keys) = ctx.input(|i| {
            (
                i.modifiers.ctrl,
                [
                    i.key_pressed(egui::Key::Num1),
                    i.key_pressed(egui::Key::Num2),
                    i.key_pressed(egui::Key::Num3),
                    i.key_pressed(egui::Key::Num4),
                    i.key_pressed(egui::Key::Num5),
                    i.key_pressed(egui::Key::Num6),
                    i.key_pressed(egui::Key::Num7),
                    i.key_pressed(egui::Key::F),
                    i.key_pressed(egui::Key::A),
                ],
            )
        });
        if !ctrl {
            return;
        }
        let pages = [
            Page::Home,
            Page::Sort,
            Page::Duplicates,
            Page::Similar,
            Page::LargeOld,
            Page::Empty,
            Page::Settings,
        ];
        for (i, pressed) in keys[..7].iter().enumerate() {
            if *pressed {
                self.page = pages[i];
            }
        }
        if keys[7] {
            self.focus_filter = true;
        }
        if keys[8] {
            self.select_all_visible();
        }
    }

    fn select_all_visible(&mut self) {
        let folder = self.folder.clone();
        match self.page {
            Page::Sort => {
                if let Some(ref plan) = self.results.sort {
                    let paths: Vec<String> = plan
                        .moves
                        .iter()
                        .filter(|m| widgets::matches_filter(&self.sort_filter, &[widgets::base_name(&m.src), &m.category]))
                        .map(|m| m.src.clone())
                        .collect();
                    for path in paths {
                        if !self.is_pinned_str(&path) {
                            self.sort_sel.insert(path);
                        }
                    }
                }
            }
            Page::Duplicates => {
                if let Some(ref gs) = self.results.duplicates {
                    let paths: Vec<String> = gs
                        .iter()
                        .filter(|g| {
                            g.files.iter().any(|f| {
                                widgets::matches_filter(
                                    &self.dup_filter,
                                    &[widgets::base_name(&f.path), widgets::rel_path(&f.path, folder.as_deref())],
                                )
                            })
                        })
                        .flat_map(|g| g.files.iter().map(|f| f.path.clone()))
                        .collect();
                    for path in paths {
                        if !self.dup_keep.contains(&path) && !self.is_pinned_str(&path) {
                            self.dup_sel.insert(path);
                        }
                    }
                }
            }
            Page::Similar => {
                if let Some(ref gs) = self.results.similar {
                    let (keep_first, select_rest): (Vec<String>, Vec<String>) = gs
                        .iter()
                        .filter(|g| {
                            g.files.iter().any(|f| {
                                widgets::matches_filter(
                                    &self.sim_filter,
                                    &[widgets::base_name(&f.path), widgets::rel_path(&f.path, folder.as_deref())],
                                )
                            })
                        })
                        .fold((Vec::new(), Vec::new()), |(mut kf, mut sr), g| {
                            if let Some(first) = g.files.first() {
                                kf.push(first.path.clone());
                            }
                            for f in g.files.iter().skip(1) {
                                sr.push(f.path.clone());
                            }
                            (kf, sr)
                        });
                    for path in keep_first {
                        self.sim_sel.remove(&path);
                    }
                    for path in select_rest {
                        if !self.is_pinned_str(&path) {
                            self.sim_sel.insert(path);
                        }
                    }
                }
            }
            Page::LargeOld => {
                if let Some(ref fs) = self.results.large_old {
                    let left_set: HashSet<String> = self
                        .results
                        .leftovers
                        .as_ref()
                        .map(|xs| xs.iter().map(|x| x.path.to_lowercase()).collect())
                        .unwrap_or_default();
                    let paths: Vec<String> = fs
                        .iter()
                        .filter(|f| {
                            !left_set.contains(&f.path.to_lowercase())
                                && widgets::matches_filter(&self.large_filter, &[widgets::base_name(&f.path)])
                        })
                        .map(|f| f.path.clone())
                        .collect();
                    for path in paths {
                        if !self.is_pinned_str(&path) {
                            self.large_sel.insert(path);
                        }
                    }
                }
            }
            Page::Empty => {
                if let Some(ref ds) = self.results.empty_dirs {
                    let paths: Vec<String> = ds
                        .iter()
                        .filter(|d| widgets::matches_filter(&self.empty_filter, &[widgets::rel_path(d, folder.as_deref())]))
                        .cloned()
                        .collect();
                    for path in paths {
                        if !self.is_pinned_str(&path) {
                            self.empty_sel.insert(path);
                        }
                    }
                }
            }
            Page::Home | Page::Settings => {}
        }
    }

    pub fn counts(&self) -> Counts {
        let sort = self.results.sort.as_ref().map(|p| p.moves.len());
        let duplicates = match (&self.results.duplicates, &self.results.redownloads) {
            (Some(gs), Some(rs)) => Some(
                gs.iter().map(|g| g.files.len().saturating_sub(1)).sum::<usize>() + rs.len(),
            ),
            _ => None,
        };
        let reclaim = self.results.duplicates.as_ref().map(|gs| {
            gs.iter()
                .map(|g| g.size.saturating_mul(g.files.len().saturating_sub(1) as u64))
                .sum()
        });
        let similar = self
            .results
            .similar
            .as_ref()
            .map(|gs| gs.iter().map(|g| g.files.len()).sum());
        let large_old = match (&self.results.large_old, &self.results.leftovers) {
            (Some(l), Some(x)) => {
                let mut s = HashSet::new();
                for f in l {
                    s.insert(f.path.to_lowercase());
                }
                for item in x {
                    s.insert(item.path.to_lowercase());
                }
                Some(s.len())
            }
            _ => None,
        };
        let empty = self.results.empty_dirs.as_ref().map(Vec::len);
        Counts {
            sort,
            duplicates,
            similar,
            large_old,
            empty,
            reclaim,
        }
    }
}

impl eframe::App for DeclutterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events(ctx);
        self.thumbs.poll(ctx);
        self.handle_dropped_files(ctx);
        self.handle_shortcuts(ctx);

        let p = self.palette;
        let c = self.counts();

        // Sidebar navigation rail
        egui::SidePanel::left("sidebar")
            .exact_width(224.0)
            .show_separator_line(false)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.image((self.logo.id(), egui::vec2(36.0, 36.0)));
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(egui::RichText::new("Declutter").font(theme::semibold(19.0)).color(p.text));
                        ui.label(egui::RichText::new(format!("v{}", self.version)).monospace().size(11.0).color(p.text_subtle));
                    });
                });
                ui.add_space(20.0);

                ui.spacing_mut().item_spacing.y = 4.0;
                let items = [
                    (Page::Home, Icon::Home, "Home", None, "Ctrl+1"),
                    (Page::Sort, Icon::Sort, "Sort by type", c.sort, "Ctrl+2"),
                    (Page::Duplicates, Icon::Copy, "Duplicates", c.duplicates, "Ctrl+3"),
                    (Page::Similar, Icon::Image, "Similar images", c.similar, "Ctrl+4"),
                    (Page::LargeOld, Icon::Storage, "Large & old", c.large_old, "Ctrl+5"),
                    (Page::Empty, Icon::Folder, "Empty folders", c.empty, "Ctrl+6"),
                ];
                for (page, icon, label, count, hint) in items {
                    if page == Page::Sort {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);
                    }
                    if widgets::nav_item(ui, p, icon, label, count, self.page == page)
                        .on_hover_text(hint)
                        .clicked()
                    {
                        self.page = page;
                    }
                }

                // Bottom area: space freed chip + Settings
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    if widgets::nav_item(ui, p, Icon::Settings, "Settings", None, self.page == Page::Settings)
                        .on_hover_text("Ctrl+7")
                        .clicked()
                    {
                        self.page = Page::Settings;
                    }
                    ui.add_space(8.0);
                    if self.freed.bytes > 0 || self.freed.files > 0 {
                        widgets::subtle_card_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new("Space reclaimed").size(11.5).color(p.text_subtle));
                            ui.label(
                                egui::RichText::new(human_size(self.freed.bytes as f64))
                                    .monospace()
                                    .size(16.0)
                                    .strong()
                                    .color(p.accent_text),
                            );
                            ui.label(
                                egui::RichText::new(widgets::plural(self.freed.files as usize, "item"))
                                    .monospace()
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        });
                    }
                });
            });

        // Bottom status bar
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(40.0)
            .frame(
                egui::Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let dot_c = if self.busy || matches!(self.status, ScanStatus::Scanning | ScanStatus::Cancelling) {
                        p.accent
                    } else if self.status == ScanStatus::Error {
                        p.danger
                    } else {
                        p.success
                    };
                    let (dr, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dr.center(), 4.0, dot_c);
                    let reserve = if self.is_working() { 360.0 } else { 290.0 };
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width() - reserve, 20.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let text = egui::RichText::new(&self.message).size(12.5).color(p.text_muted);
                            ui.add(egui::Label::new(text).truncate()).on_hover_text(&self.message);
                        },
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let scanning = matches!(self.status, ScanStatus::Scanning | ScanStatus::Cancelling);
                        if scanning {
                            if widgets::button(ui, p, BtnKind::Secondary, None, "Cancel", self.status == ScanStatus::Scanning).clicked() {
                                self.cancel_scan();
                            }
                            let frac = self.progress.as_ref().and_then(|pr| {
                                pr.total.filter(|&t| t > 0).map(|t| pr.done as f32 / t as f32)
                            });
                            widgets::progress_bar(ui, p, frac, 180.0);
                            if let Some(eta) = self.progress.as_ref().and_then(|pr| pr.eta_secs) {
                                ui.label(egui::RichText::new(widgets::eta_text(eta)).size(12.0).color(p.text_subtle));
                            }
                        } else if matches!(self.page, Page::Home | Page::Settings) {
                            widgets::keycap(ui, p, "Ctrl+1–7");
                            ui.label(egui::RichText::new("Switch tabs").size(12.0).color(p.text_muted));
                        } else if !self.busy {
                            widgets::keycap(ui, p, "Esc");
                            ui.label(egui::RichText::new("Close").size(11.5).color(p.text_subtle));
                            ui.add_space(8.0);
                            widgets::keycap(ui, p, "Ctrl+A");
                            ui.label(egui::RichText::new("Select").size(11.5).color(p.text_subtle));
                            ui.add_space(8.0);
                            widgets::keycap(ui, p, "Ctrl+F");
                            ui.label(egui::RichText::new("Filter").size(11.5).color(p.text_subtle));
                        }
                    });
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(28, 24)),
            )
            .show(ctx, |ui| {
                match self.page {
                    Page::Home => screens::home::show(self, ui),
                    Page::Sort => screens::sort::show(self, ui),
                    Page::Duplicates => screens::duplicates::show(self, ui),
                    Page::Similar => screens::similar::show(self, ui),
                    Page::LargeOld => screens::large_old::show(self, ui),
                    Page::Empty => screens::empty::show(self, ui),
                    Page::Settings => screens::settings::show(self, ui),
                }
            });

        // Drag-over visual overlay
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering {
            let rect = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            painter.rect_filled(rect, CornerRadius::ZERO, p.scrim);
            let inner = rect.shrink(36.0);
            painter.rect_filled(inner, CornerRadius::same(16), p.surface.gamma_multiply(0.95));
            painter.rect_stroke(inner, CornerRadius::same(16), Stroke::new(2.0_f32, p.accent), StrokeKind::Inside);
            painter.text(
                inner.center(),
                egui::Align2::CENTER_CENTER,
                "Drop a folder to tidy it",
                egui::FontId::proportional(24.0),
                p.accent_text,
            );
        }

        // Bottom-left toasts (never overlap the primary action button on the right)
        if !self.toasts.is_empty() {
            egui::Area::new(egui::Id::new("toasts"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(256.0, -52.0))
                .show(ctx, |ui| {
                    for toast in &self.toasts {
                        let stroke_c = if toast.is_error { p.danger } else { p.border };
                        let ic = if toast.is_error { Icon::Warning } else { Icon::Info };
                        let ic_c = if toast.is_error { p.danger_text } else { p.accent_text };
                        egui::Frame::new()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.0_f32, stroke_c))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 8))
                            .shadow(p.flyout_shadow)
                            .show(ui, |ui| {
                                ui.set_max_width(420.0);
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                                    icons::paint(ui.painter(), ir, ic, ic_c);
                                    ui.label(egui::RichText::new(&toast.text).size(13.0).color(p.text));
                                });
                            });
                        ui.add_space(8.0);
                    }
                });
        }

        // Centered modal confirm dialog
        if let Some(conf) = self.confirm.take() {
            let mut keep = true;
            let mut accepted = false;
            egui::Area::new(egui::Id::new("confirm_scrim"))
                .order(egui::Order::Tooltip)
                .fixed_pos(ctx.screen_rect().min)
                .show(ctx, |ui| {
                    let rect = ctx.screen_rect();
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.scrim);
                    let (_r, _) = ui.allocate_exact_size(rect.size(), egui::Sense::click());
                });
            egui::Window::new(&conf.title)
                .id(egui::Id::new("confirm_dialog"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .fixed_size(egui::vec2(440.0, 0.0))
                .title_bar(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(16))
                        .inner_margin(Margin::same(24))
                        .shadow(p.flyout_shadow),
                )
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(&conf.title).size(18.0).strong().color(p.text));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&conf.body).size(13.5).color(p.text_muted));
                    ui.add_space(20.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let kind = if conf.danger { BtnKind::Danger } else { BtnKind::Primary };
                        if widgets::button(ui, p, kind, None, &conf.confirm_label, true).clicked() {
                            accepted = true;
                            keep = false;
                        }
                        if widgets::button(ui, p, BtnKind::Secondary, None, "Cancel", true).clicked() {
                            keep = false;
                        }
                    });
                });
            if accepted {
                match conf.on_confirm {
                    ConfirmAction::Run(act) => self.execute_action(ctx, act),
                    ConfirmAction::DeletePreset(id) => match self.backend.delete_preset(&id) {
                        Ok(list) => {
                            self.presets = list;
                            if self.settings.active_preset.as_deref() == Some(id.as_str()) {
                                self.settings.active_preset = None;
                            }
                            self.toast("Preset deleted.", false);
                        }
                        Err(e) => self.toast(e, true),
                    },
                    ConfirmAction::ResetSpaceFreed => match self.backend.reset_space_freed() {
                        Ok(f) => {
                            self.freed = f;
                            self.toast("Space reclaimed tally reset.", false);
                        }
                        Err(e) => self.toast(e, true),
                    },
                }
            } else if keep {
                self.confirm = Some(conf);
            }
        }

        // Centered alert dialog
        if let Some(alert) = self.alert.take() {
            let mut keep = true;
            let mut reveal_it = None;
            egui::Area::new(egui::Id::new("alert_scrim"))
                .order(egui::Order::Tooltip)
                .fixed_pos(ctx.screen_rect().min)
                .show(ctx, |ui| {
                    let rect = ctx.screen_rect();
                    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.scrim);
                    let (_r, _) = ui.allocate_exact_size(rect.size(), egui::Sense::click());
                });
            egui::Window::new(&alert.title)
                .id(egui::Id::new("alert_dialog"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .fixed_size(egui::vec2(460.0, 0.0))
                .title_bar(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(16))
                        .inner_margin(Margin::same(24))
                        .shadow(p.flyout_shadow),
                )
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(&alert.title).size(18.0).strong().color(p.text));
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(&alert.body).size(13.0).color(p.text_muted));
                    });
                    ui.add_space(20.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, p, BtnKind::Primary, None, "OK", true).clicked() {
                            keep = false;
                        }
                        if let Some(ref rp) = alert.reveal_path {
                            if widgets::button(ui, p, BtnKind::Secondary, Some(Icon::Open), "Show in Explorer", true).clicked() {
                                reveal_it = Some(rp.clone());
                            }
                        }
                    });
                });
            if let Some(rp) = reveal_it {
                self.reveal(&rp);
            }
            if keep {
                self.alert = Some(alert);
            }
        }
    }
}
