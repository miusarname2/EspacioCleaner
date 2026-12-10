use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Opens a folder in the OS native file manager (Explorer, Finder, or Linux file manager).
pub fn open_folder(path: &Path) {
    let target = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };

    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe").arg(target).spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(target).spawn();
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

/// Opens the OS native file manager and highlights the specific file when supported.
pub fn reveal_file(path: &Path) {
    #[cfg(windows)]
    {
        if path.exists() {
            let arg = format!("/select,\"{}\"", path.display());
            let _ = Command::new("explorer.exe").raw_arg(&arg).spawn();
        } else if let Some(parent) = path.parent() {
            open_folder(parent);
        }
    }

    #[cfg(target_os = "macos")]
    {
        if path.exists() {
            let _ = Command::new("open").arg("-R").arg(path).spawn();
        } else if let Some(parent) = path.parent() {
            open_folder(parent);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if path.exists() {
            let uri = format!("file://{}", path.to_string_lossy());
            let dbus_ok = Command::new("dbus-send")
                .args([
                    "--session",
                    "--dest=org.freedesktop.FileManager1",
                    "--type=method_call",
                    "/org/freedesktop/FileManager1",
                    "org.freedesktop.FileManager1.ShowItems",
                    &format!("array:string:{}", uri),
                    "string:",
                ])
                .spawn()
                .is_ok();
            if !dbus_ok {
                if let Some(parent) = path.parent() {
                    open_folder(parent);
                }
            }
        } else if let Some(parent) = path.parent() {
            open_folder(parent);
        }
    }
}
