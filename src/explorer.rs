use std::path::Path;
use std::process::Command;

/// Opens a folder directly in Windows File Explorer.
pub fn open_folder(path: &Path) {
    let target = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    let _ = Command::new("explorer.exe").arg(target).spawn();
}

/// Opens Windows File Explorer and highlights the specific file.
pub fn reveal_file(path: &Path) {
    if path.exists() {
        let arg = format!("/select,\"{}\"", path.display());
        let _ = Command::new("explorer.exe").raw_arg(&arg).spawn();
    } else if let Some(parent) = path.parent() {
        open_folder(parent);
    }
}

#[cfg(not(windows))]
trait CommandExtPlaceholder {}

#[cfg(windows)]
use std::os::windows::process::CommandExt;
