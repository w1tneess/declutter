#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod screens;
mod theme;
mod thumbs;
mod widgets;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use declutter_app::{App, Core};
use declutter_core::diag;
use declutter_core::platform::{acquire_single_instance, SystemPlatform};
use declutter_core::Ctx;
use eframe::egui;

const WINDOW_TITLE: &str = "Declutter";

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let app = App::new(Arc::new(SystemPlatform), Arc::new(Core));

    if args.iter().any(|a| a == "--remind") {
        run_remind(&app);
        return Ok(());
    }

    let _single = match acquire_single_instance(WINDOW_TITLE) {
        Some(guard) => guard,
        None => return Ok(()),
    };

    let initial_folder = args.into_iter().find(|a| !a.starts_with('-'));

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([840.0, 560.0])
        .with_drag_and_drop(true);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(app::DeclutterApp::new(cc, app, initial_folder)))),
    )
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../../assets/icon.ico");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = (img.width(), img.height());
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// `--remind`: headless scan-only mode. Never moves or deletes anything; logs errors; shows one toast.
fn run_remind(app: &Arc<App>) {
    let ctx = Ctx::new(Arc::new(SystemPlatform));
    match catch_unwind(AssertUnwindSafe(|| app.remind())) {
        Ok(Ok(Some(text))) => {
            diag::info(&ctx, "reminder notification shown");
            if let Err(e) = winrt_notification::Toast::new(winrt_notification::Toast::POWERSHELL_APP_ID)
                .title("Declutter")
                .text1(&text)
                .show()
            {
                diag::warn(&ctx, &format!("reminder toast failed: {e}"));
            }
        }
        Ok(Ok(None)) => {}
        Ok(Err(err)) => diag::warn(&ctx, &format!("reminder scan skipped: {err}")),
        Err(_) => diag::error(&ctx, "reminder panicked"),
    }
}
