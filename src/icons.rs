use crate::model::IconRgba;
use std::fs;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, HGDIOBJ, ReleaseDC,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::UI::Shell::{ExtractIconExW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

/// Parses a Windows Registry DisplayIcon string like `"C:\Program Files\App\app.exe",0`
pub fn parse_display_icon(raw: &str) -> Option<(PathBuf, i32)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let (path_part, idx) = if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(end_quote) = rest.find('"') {
            let p = &rest[..end_quote];
            let after = rest[end_quote + 1..].trim();
            let idx = after
                .strip_prefix(',')
                .and_then(|s| s.trim().parse::<i32>().ok())
                .unwrap_or(0);
            (p.to_string(), idx)
        } else {
            (rest.to_string(), 0)
        }
    } else if let Some(comma) = trimmed.rfind(',') {
        let maybe_idx = trimmed[comma + 1..].trim();
        if let Ok(idx) = maybe_idx.parse::<i32>() {
            (trimmed[..comma].trim().to_string(), idx)
        } else {
            (trimmed.to_string(), 0)
        }
    } else {
        (trimmed.to_string(), 0)
    };

    let expanded = expand_env_vars(&path_part);
    let pb = PathBuf::from(expanded);
    if pb.exists() {
        Some((pb, idx))
    } else {
        None
    }
}

pub fn expand_env_vars(s: &str) -> String {
    let mut out = s.to_string();
    for (var, val) in std::env::vars() {
        let pattern = format!("%{}%", var);
        if let Some(pos) = out.to_ascii_lowercase().find(&pattern.to_ascii_lowercase()) {
            let end = pos + pattern.len();
            out.replace_range(pos..end, &val);
        }
    }
    out
}

/// Finds the most representative executable in a folder (up to depth 2) to extract an app logo.
pub fn find_best_exe_in_dir(dir: &Path, app_name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<(i32, PathBuf)> = Vec::new();
    collect_exes(dir, 0, 2, &mut candidates, app_name);
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, p)| p)
}

fn collect_exes(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(i32, PathBuf)>,
    app_name: &str,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let app_lower = app_name.to_ascii_lowercase();
    let app_tokens: Vec<&str> = app_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 3)
        .collect();

    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_file() {
            let is_exe = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("exe"))
                .unwrap_or(false);
            if !is_exe {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();

            if stem.contains("unins")
                || stem.contains("uninstall")
                || stem.contains("updater")
                || stem.contains("crash")
                || stem.contains("helper")
                || stem == "setup"
                || stem == "install"
            {
                continue;
            }

            let mut score: i32 = if depth == 0 { 50 } else { 15 };
            if stem == app_lower {
                score += 100;
            }
            for tok in &app_tokens {
                if stem.contains(tok) {
                    score += 40;
                }
            }
            if let Ok(meta) = entry.metadata() {
                if meta.len() > 500_000 {
                    score += 10;
                }
            }
            out.push((score, path));
        } else if ft.is_dir() && depth < max_depth {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name == "bin" || name == "app" || name == "current" || depth == 0 {
                collect_exes(&path, depth + 1, max_depth, out, app_name);
            }
        }
    }
}

/// Extracts an icon from a `.exe`, `.dll`, or `.ico` path into an RGBA image buffer.
pub fn extract_icon_rgba(path: &Path, icon_index: i32) -> Option<IconRgba> {
    let mut wide: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .collect();
    wide.push(0);

    unsafe {
        let mut hicon_large = HICON::default();
        let count = ExtractIconExW(
            PCWSTR(wide.as_ptr()),
            icon_index,
            Some(&mut hicon_large),
            None,
            1,
        );

        let hicon = if count > 0 && !hicon_large.is_invalid() {
            hicon_large
        } else {
            let mut shfi = SHFILEINFOW::default();
            let res = SHGetFileInfoW(
                PCWSTR(wide.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(0),
                Some(&mut shfi),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            );
            if res != 0 && !shfi.hIcon.is_invalid() {
                shfi.hIcon
            } else {
                return None;
            }
        };

        let rgba = hicon_to_rgba(hicon);
        let _ = DestroyIcon(hicon);
        rgba
    }
}

unsafe fn hicon_to_rgba(hicon: HICON) -> Option<IconRgba> {
    let mut icon_info = ICONINFO::default();
    if unsafe { GetIconInfo(hicon, &mut icon_info) }.is_err() {
        return None;
    }

    let hbm_color = icon_info.hbmColor;
    let hbm_mask = icon_info.hbmMask;

    let result = if !hbm_color.is_invalid() {
        unsafe { read_color_bitmap(hbm_color, hbm_mask) }
    } else {
        None
    };

    if !hbm_color.is_invalid() {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        }
    }
    if !hbm_mask.is_invalid() {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        }
    }

    result
}

unsafe fn read_color_bitmap(hbm_color: HBITMAP, hbm_mask: HBITMAP) -> Option<IconRgba> {
    let mut bmp = BITMAP::default();
    let got = unsafe {
        GetObjectW(
            HGDIOBJ(hbm_color.0),
            size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        )
    };
    if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        return None;
    }

    let width = bmp.bmWidth as u32;
    let height = bmp.bmHeight as u32;
    let pixel_count = (width * height) as usize;

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = bmp.bmWidth;
    bmi.bmiHeader.biHeight = -bmp.bmHeight; // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;

    let mut bgra = vec![0u8; pixel_count * 4];
    let hdc = unsafe { GetDC(None) };
    if hdc.is_invalid() {
        return None;
    }

    let lines = unsafe {
        GetDIBits(
            hdc,
            hbm_color,
            0,
            height,
            Some(bgra.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };

    if lines == 0 {
        unsafe {
            let _ = ReleaseDC(None, hdc);
        }
        return None;
    }

    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
    let mut mask_bgra = Vec::new();
    if !has_alpha && !hbm_mask.is_invalid() {
        mask_bgra.resize(pixel_count * 4, 0);
        let mut mask_bmi = bmi;
        let _ = unsafe {
            GetDIBits(
                hdc,
                hbm_mask,
                0,
                height,
                Some(mask_bgra.as_mut_ptr() as *mut _),
                &mut mask_bmi,
                DIB_RGB_COLORS,
            )
        };
    }

    unsafe {
        let _ = ReleaseDC(None, hdc);
    }

    let mut rgba = Vec::with_capacity(pixel_count * 4);
    for i in 0..pixel_count {
        let b = bgra[i * 4];
        let g = bgra[i * 4 + 1];
        let r = bgra[i * 4 + 2];
        let a = if has_alpha {
            bgra[i * 4 + 3]
        } else if !mask_bgra.is_empty() {
            // White in mask (255) = transparent, black (0) = opaque
            if mask_bgra[i * 4] > 128 { 0 } else { 255 }
        } else {
            255
        };
        rgba.push(r);
        rgba.push(g);
        rgba.push(b);
        rgba.push(a);
    }

    Some(IconRgba {
        width,
        height,
        pixels: rgba,
    })
}
