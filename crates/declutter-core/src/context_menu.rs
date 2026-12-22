//! Optional per-user Windows Explorer context-menu entry ("Tidy with Declutter").
//! Uses `HKCU\Software\Classes\Directory\shell\Declutter` so no admin rights are required.

use std::ffi::OsStr;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const KEY: &str = r"HKCU\Software\Classes\Directory\shell\Declutter";
const CMD_KEY: &str = r"HKCU\Software\Classes\Directory\shell\Declutter\command";
const LABEL: &str = "Tidy with Declutter";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn reg_exe() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("System32")
        .join("reg.exe")
}

fn run_reg<S: AsRef<OsStr>>(args: &[S]) -> std::io::Result<Output> {
    Command::new(reg_exe())
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
}

pub fn register_args(exe: &Path) -> Result<(Vec<String>, Vec<String>, Vec<String>), String> {
    let exe_text = exe.to_str().unwrap_or_default();
    let plain = !exe_text.contains(['"', '%']) && !exe_text.chars().any(char::is_control);
    if !exe.is_absolute() || !plain || !exe_text.to_lowercase().ends_with(".exe") {
        return Err("Declutter's location can't be used for the Explorer menu.".into());
    }
    let command = format!("\"{exe_text}\" \"%1\"");
    let label = vec!["add", KEY, "/ve", "/d", LABEL, "/f"]
        .into_iter()
        .map(String::from)
        .collect();
    let icon = vec!["add", KEY, "/v", "Icon", "/d", exe_text, "/f"]
        .into_iter()
        .map(String::from)
        .collect();
    let cmd = vec!["add", CMD_KEY, "/ve", "/d", &command, "/f"]
        .into_iter()
        .map(String::from)
        .collect();
    Ok((label, icon, cmd))
}

pub fn is_enabled() -> bool {
    run_reg(&["query", CMD_KEY]).is_ok_and(|o| o.status.success())
}

pub fn enable(exe: &Path) -> Result<bool, String> {
    let (label, icon, cmd) = register_args(exe)?;
    for args in [label, icon, cmd] {
        let out = run_reg(args.as_slice())
            .map_err(|e| format!("Could not add the Explorer menu entry: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "Could not add the Explorer menu entry: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    Ok(is_enabled())
}

pub fn disable() -> Result<bool, String> {
    if !is_enabled() {
        return Ok(false);
    }
    let out = run_reg(&["delete", KEY, "/f"])
        .map_err(|e| format!("Could not remove the Explorer menu entry: {e}"))?;
    if !out.status.success() && is_enabled() {
        return Err(format!(
            "Could not remove the Explorer menu entry: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(is_enabled())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exe_path_and_builds_hkcu_args() {
        let (label, icon, cmd) =
            register_args(Path::new(r"C:\Apps\Declutter\declutter.exe")).unwrap();
        assert_eq!(label[1], KEY);
        assert_eq!(icon[3], "Icon");
        assert_eq!(cmd[4], r#""C:\Apps\Declutter\declutter.exe" "%1""#);
        assert!(register_args(Path::new(r"declutter.exe")).is_err());
        assert!(register_args(Path::new(r#"C:\a"b\declutter.exe"#)).is_err());
        assert!(register_args(Path::new(r"C:\%TEMP%\declutter.exe")).is_err());
    }
}
