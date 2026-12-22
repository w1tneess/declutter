//! Local rotating diagnostics log. Never contains file contents and never leaves this computer.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::ctx::Ctx;
use crate::platform::{local_time_string, windows_version};

const LOG_DIR: &str = "logs";
const LOG_FILE: &str = "declutter.log";
const MAX_BYTES: u64 = 1024 * 1024; // 1 MiB
const KEEP_FILES: usize = 3;
const TAIL_LINES: usize = 200;

static LOG_LOCK: Mutex<()> = Mutex::new(());

pub fn log_dir(ctx: &Ctx) -> PathBuf {
    ctx.platform.data_dir().join(LOG_DIR)
}

pub fn log_path(ctx: &Ctx) -> PathBuf {
    log_dir(ctx).join(LOG_FILE)
}

pub fn info(ctx: &Ctx, msg: &str) {
    write_line(ctx, "INFO", msg);
}

pub fn warn(ctx: &Ctx, msg: &str) {
    write_line(ctx, "WARN", msg);
}

pub fn error(ctx: &Ctx, msg: &str) {
    write_line(ctx, "ERROR", msg);
}

fn write_line(ctx: &Ctx, level: &str, msg: &str) {
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = log_dir(ctx);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join(LOG_FILE);
    rotate_if_needed(&path);
    let ts = local_time_string(ctx.now()).unwrap_or_else(|| "unknown-time".into());
    let clean = msg.replace(['\r', '\n'], " ");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "[{ts}] [{level}] {clean}");
    }
}

fn rotate_if_needed(path: &Path) {
    let Ok(md) = fs::metadata(path) else {
        return;
    };
    if md.len() < MAX_BYTES {
        return;
    }
    for i in (1..KEEP_FILES).rev() {
        let from = rotated_name(path, i);
        let to = rotated_name(path, i + 1);
        if from.exists() {
            let _ = fs::rename(&from, &to);
        }
    }
    let first = rotated_name(path, 1);
    let _ = fs::rename(path, &first);
}

fn rotated_name(path: &Path, index: usize) -> PathBuf {
    PathBuf::from(format!("{}.{index}", path.display()))
}

/// Plain-text report users can inspect before sharing.
pub fn diagnostics_report(ctx: &Ctx, version: &str) -> String {
    let os = windows_version();
    let path = log_path(ctx);
    let tail = fs::read_to_string(&path).map_or_else(
        |_| "(no log entries yet)".to_string(),
        |text| {
            let lines: Vec<&str> = text.lines().collect();
            let start = lines.len().saturating_sub(TAIL_LINES);
            if lines.is_empty() {
                "(no log entries yet)".to_string()
            } else {
                lines[start..].join("\n")
            }
        },
    );
    format!(
        "Declutter {version}\nWindows: {os}\nLog file: {}\n\n--- Recent log (last {TAIL_LINES} lines) ---\n{tail}\n",
        path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::test_support::ctx;

    #[test]
    fn writes_and_reports_log_lines() {
        let t = tempfile::tempdir().unwrap();
        let c = ctx(t.path());
        info(&c, "scan started");
        warn(&c, "line1\nline2");
        let report = diagnostics_report(&c, "1.0.0");
        assert!(report.contains("Declutter 1.0.0"));
        assert!(report.contains("[INFO] scan started"));
        assert!(report.contains("[WARN] line1 line2"));
    }

    #[test]
    fn rotates_when_over_limit() {
        let t = tempfile::tempdir().unwrap();
        let c = ctx(t.path());
        let p = log_path(&c);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, vec![b'x'; MAX_BYTES as usize + 10]).unwrap();
        info(&c, "after rotate");
        assert!(rotated_name(&p, 1).exists());
        assert!(fs::read_to_string(&p).unwrap().contains("after rotate"));
    }
}
