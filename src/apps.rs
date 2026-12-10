use crate::model::{
    AppEntry, AppFolder, FolderStats, RawScanData, ScanControl, ScanResult, UserFolderShortcut,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::collections::HashMap;

#[cfg(windows)]
use crate::icons::{extract_icon_rgba, find_best_exe_in_dir, parse_display_icon};
#[cfg(windows)]
use crate::model::IconRgba;
#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};

fn normalize_app_key(name: &str) -> String {
    name.to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

#[cfg(windows)]
fn normalize_path_key(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().to_ascii_lowercase())
}

#[cfg(windows)]
fn is_under_root(path: &Path, root: &Path) -> bool {
    #[cfg(windows)]
    let sep = '\\';
    #[cfg(not(windows))]
    let sep = '/';

    let p = path.to_string_lossy().to_ascii_lowercase();
    let r = root.to_string_lossy().to_ascii_lowercase();
    let r_trimmed = r.trim_end_matches(sep);
    if r_trimmed.is_empty() {
        return true; // Root "/" on Unix
    }
    p == r_trimmed || p.starts_with(&format!("{}{}", r_trimmed, sep))
}

fn is_claimed_or_overlapping(candidate: &Path, claimed: &HashSet<PathBuf>) -> bool {
    #[cfg(windows)]
    let sep = '\\';
    #[cfg(not(windows))]
    let sep = '/';

    let cand_lower = candidate.to_string_lossy().to_ascii_lowercase();
    let cand_prefix = format!("{}{}", cand_lower.trim_end_matches(sep), sep);
    for c in claimed {
        let c_lower = c.to_string_lossy().to_ascii_lowercase();
        let c_prefix = format!("{}{}", c_lower.trim_end_matches(sep), sep);
        if cand_lower == c_lower
            || cand_lower.starts_with(&c_prefix)
            || c_lower.starts_with(&cand_prefix)
        {
            return true;
        }
    }
    false
}

fn app_tokens(name: &str, publisher: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let stop_words = [
        "the",
        "for",
        "windows",
        "macos",
        "linux",
        "microsoft",
        "inc",
        "corp",
        "corporation",
        "llc",
        "ltd",
        "software",
        "app",
        "setup",
        "installer",
        "edition",
        "x64",
        "x86",
        "64-bit",
        "32-bit",
        "version",
        "update",
    ];
    for raw in name.split(|c: char| !c.is_alphanumeric()) {
        let t = raw.to_ascii_lowercase();
        if t.len() >= 3
            && !stop_words.contains(&t.as_str())
            && !t.chars().all(|c| c.is_ascii_digit())
        {
            tokens.push(t);
        }
    }
    if tokens.is_empty() && !publisher.is_empty() {
        for raw in publisher.split(|c: char| !c.is_alphanumeric()) {
            let t = raw.to_ascii_lowercase();
            if t.len() >= 3 && !stop_words.contains(&t.as_str()) {
                tokens.push(t);
            }
        }
    }
    tokens
}

pub fn build_scan_result(raw: RawScanData, control: &ScanControl) -> ScanResult {
    if let Ok(mut guard) = control.phase_label.lock() {
        *guard = "Clasificando programas y extrayendo íconos...".to_string();
    }

    let apps = discover_apps(&raw);
    let caches = crate::caches::detect_known_caches(&raw);
    let user_shortcuts = build_user_shortcuts(&raw);

    let mut categories: Vec<_> = raw.categories.into_iter().collect();
    categories.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes));

    if let Ok(mut guard) = control.phase_label.lock() {
        *guard = "Buscando archivos duplicados y similares...".to_string();
    }
    let (duplicates, similar_files) =
        crate::duplicates::analyze_duplicates_and_similar(&raw.dup_candidates);

    ScanResult {
        root: raw.root,
        total_bytes: raw.total_bytes,
        total_disk_bytes: raw.total_disk_bytes,
        total_files: raw.total_files,
        total_dirs: raw.total_dirs,
        skipped_dirs: raw.skipped_dirs,
        duration_secs: raw.duration_secs,
        apps,
        caches,
        folder_stats: raw.folder_stats,
        user_shortcuts,
        categories,
        heavy_files: raw.heavy_files,
        pdf_files: raw.pdf_files,
        duplicates,
        similar_files,
    }
}

fn discover_apps(raw: &RawScanData) -> Vec<AppEntry> {
    #[cfg(windows)]
    {
        discover_apps_windows(raw)
    }
    #[cfg(target_os = "macos")]
    {
        discover_apps_macos(raw)
    }
    #[cfg(target_os = "linux")]
    {
        discover_apps_linux(raw)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = raw;
        Vec::new()
    }
}

// ---------------------------------------------------------------------------
// Windows App Discovery (Registry + Program Files / AppData / ProgramData)
// ---------------------------------------------------------------------------

#[cfg(windows)]
#[derive(Debug, Clone)]
struct RegistryApp {
    name: String,
    publisher: String,
    version: String,
    install_location: Option<PathBuf>,
    display_icon: Option<(PathBuf, i32)>,
    uninstall_exe: Option<PathBuf>,
    estimated_bytes: u64,
}

#[cfg(windows)]
fn read_registry_apps() -> Vec<RegistryApp> {
    let mut apps = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();

    let roots = [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ];

    for (hive, subkey_path) in roots {
        let Ok(root_key) = RegKey::predef(hive).open_subkey_with_flags(subkey_path, KEY_READ)
        else {
            continue;
        };

        for key_name in root_key.enum_keys().flatten() {
            let Ok(app_key) = root_key.open_subkey_with_flags(&key_name, KEY_READ) else {
                continue;
            };

            let sys_comp: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
            if sys_comp == 1 {
                continue;
            }
            if app_key.get_value::<String, _>("ParentKeyName").is_ok() {
                continue;
            }
            let release_type: String = app_key.get_value("ReleaseType").unwrap_or_default();
            if release_type.eq_ignore_ascii_case("Update")
                || release_type.eq_ignore_ascii_case("Hotfix")
                || release_type.eq_ignore_ascii_case("Security Update")
            {
                continue;
            }

            let name: String = app_key.get_value("DisplayName").unwrap_or_default();
            let name = name.trim().to_string();
            if name.is_empty()
                || name.starts_with("KB")
                || name.contains("Security Update")
                || name.contains("Hotfix for")
            {
                continue;
            }

            let norm_name = normalize_app_key(&name);
            if !seen_names.insert(norm_name) {
                continue;
            }

            let publisher: String = app_key
                .get_value::<String, _>("Publisher")
                .unwrap_or_default()
                .trim()
                .to_string();
            let version: String = app_key
                .get_value::<String, _>("DisplayVersion")
                .unwrap_or_default()
                .trim()
                .to_string();

            let install_location = app_key
                .get_value::<String, _>("InstallLocation")
                .ok()
                .and_then(|s| clean_dir_path(&s));

            let display_icon = app_key
                .get_value::<String, _>("DisplayIcon")
                .ok()
                .and_then(|s| parse_display_icon(&s));

            let uninstall_exe = app_key
                .get_value::<String, _>("UninstallString")
                .ok()
                .and_then(|s| parse_display_icon(&s).map(|(p, _)| p));

            let est_kb: u32 = app_key.get_value("EstimatedSize").unwrap_or(0);

            apps.push(RegistryApp {
                name,
                publisher,
                version,
                install_location,
                display_icon,
                uninstall_exe,
                estimated_bytes: (est_kb as u64) * 1024,
            });
        }
    }

    apps
}

#[cfg(windows)]
fn clean_dir_path(raw: &str) -> Option<PathBuf> {
    let s = raw.trim().trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }
    let pb = PathBuf::from(s);
    if pb.is_dir() {
        Some(pb)
    } else if pb.is_file() {
        pb.parent().map(|p| p.to_path_buf())
    } else {
        None
    }
}

#[cfg(windows)]
fn is_generic_windows_dir(path: &Path) -> bool {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    let trimmed = lower.trim_end_matches('\\');
    trimmed.ends_with("\\windows")
        || trimmed.ends_with("\\windows\\system32")
        || trimmed.ends_with("\\windows\\syswow64")
        || trimmed.ends_with("\\windows\\installer")
        || trimmed.ends_with("\\program files")
        || trimmed.ends_with("\\program files (x86)")
        || trimmed.ends_with("\\programdata")
        || trimmed.ends_with("\\appdata")
        || trimmed.ends_with("\\appdata\\local")
        || trimmed.ends_with("\\appdata\\roaming")
        || trimmed.ends_with("\\appdata\\locallow")
        || trimmed.ends_with("\\users")
}

#[cfg(windows)]
fn classify_windows_folder_role(path: &Path) -> String {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    if lower.contains("\\appdata\\local\\") || lower.ends_with("\\appdata\\local") {
        "Datos locales y caché (AppData\\Local)".to_string()
    } else if lower.contains("\\appdata\\roaming\\") || lower.ends_with("\\appdata\\roaming") {
        "Configuración y perfil (AppData\\Roaming)".to_string()
    } else if lower.contains("\\appdata\\locallow\\") {
        "Datos auxiliares (AppData\\LocalLow)".to_string()
    } else if lower.contains("\\programdata\\") {
        "Datos compartidos (ProgramData)".to_string()
    } else if lower.contains("\\program files (x86)\\") {
        "Instalación (Program Files x86)".to_string()
    } else if lower.contains("\\program files\\") {
        "Instalación (Program Files)".to_string()
    } else if lower.contains("\\steamapps\\")
        || lower.contains("\\xboxgames\\")
        || lower.contains("\\epic games\\")
        || lower.contains("\\riot games\\")
    {
        "Biblioteca de juegos".to_string()
    } else if lower.contains("\\saved games\\") || lower.contains("\\documents\\") {
        "Archivos y partidas guardadas".to_string()
    } else {
        "Carpeta del programa".to_string()
    }
}

#[cfg(windows)]
fn find_matching_stat_dir(
    target: &Path,
    stats_lookup: &HashMap<PathBuf, (PathBuf, FolderStats)>,
) -> Option<(PathBuf, FolderStats)> {
    let mut cur = Some(target);
    while let Some(p) = cur {
        if is_generic_windows_dir(p) {
            break;
        }
        let key = normalize_path_key(p);
        if let Some((orig, st)) = stats_lookup.get(&key) {
            return Some((orig.clone(), st.clone()));
        }
        cur = p.parent();
    }
    None
}

#[cfg(windows)]
fn is_software_container_parent(parent: &Path) -> bool {
    let lower = parent.to_string_lossy().to_ascii_lowercase();
    let trimmed = lower.trim_end_matches('\\');
    trimmed.ends_with("\\program files")
        || trimmed.ends_with("\\program files (x86)")
        || trimmed.ends_with("\\programdata")
        || trimmed.ends_with("\\appdata\\local")
        || trimmed.ends_with("\\appdata\\roaming")
        || trimmed.ends_with("\\appdata\\locallow")
        || trimmed.ends_with("\\steamapps\\common")
        || trimmed.ends_with("\\xboxgames")
        || trimmed.ends_with("\\epic games")
        || trimmed.ends_with("\\riot games")
}

#[cfg(windows)]
fn is_vendor_umbrella_dir(name_lower: &str) -> bool {
    matches!(
        name_lower,
        "microsoft"
            | "google"
            | "adobe"
            | "jetbrains"
            | "common files"
            | "windowsapps"
            | "packages"
            | "programs"
            | "temp"
            | "cache"
    )
}

#[cfg(windows)]
fn extract_win_app_icon(reg: &RegistryApp, folders: &[AppFolder]) -> Option<IconRgba> {
    if let Some((ref icon_path, idx)) = reg.display_icon {
        if let Some(icon) = extract_icon_rgba(icon_path, idx) {
            return Some(icon);
        }
    }
    for folder in folders {
        if let Some(exe) = find_best_exe_in_dir(&folder.path, &reg.name) {
            if let Some(icon) = extract_icon_rgba(&exe, 0) {
                return Some(icon);
            }
        }
    }
    None
}

#[cfg(windows)]
fn discover_apps_windows(raw: &RawScanData) -> Vec<AppEntry> {
    let mut stats_lookup: HashMap<PathBuf, (PathBuf, FolderStats)> =
        HashMap::with_capacity(raw.folder_stats.len());
    for (p, st) in &raw.folder_stats {
        stats_lookup.insert(normalize_path_key(p), (p.clone(), st.clone()));
    }

    let mut candidate_app_dirs: Vec<(PathBuf, FolderStats)> = Vec::new();
    for (p, st) in &raw.folder_stats {
        if st.bytes < 100 * 1024 || is_generic_windows_dir(p) {
            continue;
        }
        if let Some(parent) = p.parent() {
            if is_software_container_parent(parent) {
                candidate_app_dirs.push((p.clone(), st.clone()));
            } else if let Some(grandparent) = parent.parent() {
                if is_software_container_parent(grandparent) {
                    let pname = parent
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if is_vendor_umbrella_dir(&pname) {
                        candidate_app_dirs.push((p.clone(), st.clone()));
                    }
                }
            }
        }
    }

    let mut reg_apps = read_registry_apps();
    reg_apps.sort_by(|a, b| {
        let la = a
            .install_location
            .as_ref()
            .map(|p| p.to_string_lossy().len())
            .unwrap_or(0);
        let lb = b
            .install_location
            .as_ref()
            .map(|p| p.to_string_lossy().len())
            .unwrap_or(0);
        lb.cmp(&la)
    });

    let mut claimed: HashSet<PathBuf> = HashSet::new();
    let mut apps: Vec<AppEntry> = Vec::new();
    let mut next_id: usize = 1;

    for reg in reg_apps {
        let mut matched_folders: Vec<AppFolder> = Vec::new();

        let primary_dir = reg
            .install_location
            .clone()
            .or_else(|| {
                reg.display_icon
                    .as_ref()
                    .and_then(|(p, _)| p.parent().map(|d| d.to_path_buf()))
                    .filter(|d| !is_generic_windows_dir(d))
            })
            .or_else(|| {
                reg.uninstall_exe
                    .as_ref()
                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                    .filter(|d| !is_generic_windows_dir(d))
            });

        if let Some(ref pdir) = primary_dir {
            if is_under_root(pdir, &raw.root) {
                let mut check_dir = pdir.clone();
                if let Some(fname) = check_dir.file_name().and_then(|n| n.to_str()) {
                    if fname.eq_ignore_ascii_case("application") || fname.eq_ignore_ascii_case("bin")
                    {
                        if let Some(parent) = check_dir.parent() {
                            if !is_generic_windows_dir(parent) {
                                check_dir = parent.to_path_buf();
                            }
                        }
                    }
                }

                if let Some((orig, st)) = find_matching_stat_dir(&check_dir, &stats_lookup) {
                    if !is_claimed_or_overlapping(&orig, &claimed) && st.bytes > 0 {
                        claimed.insert(orig.clone());
                        matched_folders.push(AppFolder {
                            label: classify_windows_folder_role(&orig),
                            path: orig,
                            bytes: st.bytes,
                            disk_bytes: st.disk_bytes,
                            file_count: st.file_count,
                        });
                    }
                }
            }
        }

        let tokens = app_tokens(&reg.name, &reg.publisher);
        let app_norm = normalize_app_key(&reg.name);

        if !tokens.is_empty() {
            for (cand_path, st) in &candidate_app_dirs {
                if is_claimed_or_overlapping(cand_path, &claimed) {
                    continue;
                }
                let folder_name = cand_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                let folder_norm = normalize_app_key(folder_name);
                if folder_norm.len() < 3 {
                    continue;
                }

                let full_match = (!app_norm.is_empty() && folder_norm == app_norm)
                    || (folder_norm.len() >= 5 && app_norm.contains(&folder_norm))
                    || (app_norm.len() >= 5 && folder_norm.contains(&app_norm));

                let token_match = !tokens.is_empty()
                    && tokens
                        .iter()
                        .all(|t| folder_name.to_ascii_lowercase().contains(t));

                if full_match || token_match {
                    claimed.insert(cand_path.clone());
                    matched_folders.push(AppFolder {
                        label: classify_windows_folder_role(cand_path),
                        path: cand_path.clone(),
                        bytes: st.bytes,
                        disk_bytes: st.disk_bytes,
                        file_count: st.file_count,
                    });
                }
            }
        }

        if matched_folders.is_empty() {
            continue;
        }

        matched_folders.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        let total_bytes: u64 = matched_folders.iter().map(|f| f.bytes).sum();
        let total_disk_bytes: u64 = matched_folders.iter().map(|f| f.disk_bytes).sum();
        if total_bytes < 1024 * 1024 && reg.estimated_bytes < 5 * 1024 * 1024 {
            continue;
        }

        let icon = extract_win_app_icon(&reg, &matched_folders);

        apps.push(AppEntry {
            id: next_id,
            name: reg.name,
            publisher: reg.publisher,
            version: reg.version,
            total_bytes,
            total_disk_bytes,
            folders: matched_folders,
            icon,
            from_registry: true,
        });
        next_id += 1;
    }

    let mut unclaimed_dirs: Vec<(PathBuf, FolderStats)> = candidate_app_dirs
        .into_iter()
        .filter(|(p, st)| st.bytes >= 15 * 1024 * 1024 && !is_claimed_or_overlapping(p, &claimed))
        .collect();

    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        let up = PathBuf::from(userprofile);
        for (p, st) in &raw.folder_stats {
            if st.bytes >= 25 * 1024 * 1024
                && p.parent() == Some(up.as_path())
                && !is_claimed_or_overlapping(p, &claimed)
            {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                let lower = name.to_ascii_lowercase();
                if lower.starts_with('.')
                    || matches!(
                        lower.as_str(),
                        "scoop" | "anaconda3" | "miniconda3" | "go" | "oracle"
                    )
                {
                    unclaimed_dirs.push((p.clone(), st.clone()));
                }
            }
        }
    }

    unclaimed_dirs.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes));

    for (dir_path, st) in unclaimed_dirs {
        if is_claimed_or_overlapping(&dir_path, &claimed) {
            continue;
        }
        let folder_name = dir_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Software")
            .to_string();

        if is_vendor_umbrella_dir(&folder_name.to_ascii_lowercase()) {
            continue;
        }

        claimed.insert(dir_path.clone());

        let icon = find_best_exe_in_dir(&dir_path, &folder_name)
            .and_then(|exe| extract_icon_rgba(&exe, 0));

        let label = classify_windows_folder_role(&dir_path);
        apps.push(AppEntry {
            id: next_id,
            name: folder_name,
            publisher: "Detectado en disco".to_string(),
            version: String::new(),
            total_bytes: st.bytes,
            total_disk_bytes: st.disk_bytes,
            folders: vec![AppFolder {
                label,
                path: dir_path,
                bytes: st.bytes,
                disk_bytes: st.disk_bytes,
                file_count: st.file_count,
            }],
            icon,
            from_registry: false,
        });
        next_id += 1;
    }

    apps.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    apps
}

// ---------------------------------------------------------------------------
// macOS App Discovery (.app bundles + ~/Library/{Application Support, Caches, Containers})
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
struct MacBundleInfo {
    name: String,
    bundle_id: String,
    version: String,
    icon_file: Option<String>,
}

#[cfg(target_os = "macos")]
fn read_mac_bundle(app_dir: &Path) -> Option<MacBundleInfo> {
    let plist_path = app_dir.join("Contents").join("Info.plist");
    let fallback_name = app_dir
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("App")
        .to_string();

    if let Ok(val) = plist::Value::from_file(&plist_path) {
        if let Some(dict) = val.as_dictionary() {
            let name = dict
                .get("CFBundleDisplayName")
                .or_else(|| dict.get("CFBundleName"))
                .and_then(|v| v.as_string())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or(fallback_name);

            let bundle_id = dict
                .get("CFBundleIdentifier")
                .and_then(|v| v.as_string())
                .unwrap_or("")
                .to_string();

            let version = dict
                .get("CFBundleShortVersionString")
                .or_else(|| dict.get("CFBundleVersion"))
                .and_then(|v| v.as_string())
                .unwrap_or("")
                .to_string();

            let icon_file = dict
                .get("CFBundleIconFile")
                .or_else(|| dict.get("CFBundleIconName"))
                .and_then(|v| v.as_string())
                .map(|s| s.to_string());

            return Some(MacBundleInfo {
                name,
                bundle_id,
                version,
                icon_file,
            });
        }
    }

    Some(MacBundleInfo {
        name: fallback_name,
        bundle_id: String::new(),
        version: String::new(),
        icon_file: None,
    })
}

#[cfg(target_os = "macos")]
fn classify_macos_folder_role(path: &Path) -> String {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    if lower.ends_with(".app") {
        "Aplicación (.app)".to_string()
    } else if lower.contains("/library/application support/") {
        "Datos de aplicación (Application Support)".to_string()
    } else if lower.contains("/library/caches/") {
        "Caché temporal (Library/Caches)".to_string()
    } else if lower.contains("/library/containers/") || lower.contains("/library/group containers/")
    {
        "Contenedor sandbox (Library/Containers)".to_string()
    } else {
        "Carpeta del programa".to_string()
    }
}

#[cfg(target_os = "macos")]
fn discover_apps_macos(raw: &RawScanData) -> Vec<AppEntry> {
    let mut app_bundles: Vec<PathBuf> = Vec::new();
    for p in raw.folder_stats.keys() {
        if p.extension().and_then(|e| e.to_str()) == Some("app") {
            let s = p.to_string_lossy();
            // Only top-level .app bundles (avoid nested helpers inside Contents/)
            if !s.contains(".app/") {
                app_bundles.push(p.clone());
            }
        }
    }

    let mut support_dirs: Vec<(PathBuf, FolderStats)> = Vec::new();
    for (p, st) in &raw.folder_stats {
        if st.bytes < 100 * 1024 {
            continue;
        }
        if let Some(parent) = p.parent() {
            let pl = parent.to_string_lossy().to_ascii_lowercase();
            if pl.ends_with("/library/application support")
                || pl.ends_with("/library/caches")
                || pl.ends_with("/library/containers")
                || pl.ends_with("/library/group containers")
                || pl.ends_with("/library/developer")
            {
                support_dirs.push((p.clone(), st.clone()));
            }
        }
    }

    let mut claimed: HashSet<PathBuf> = HashSet::new();
    let mut apps: Vec<AppEntry> = Vec::new();
    let mut next_id: usize = 1;

    app_bundles.sort();
    for bundle_path in app_bundles {
        let Some(st) = raw.folder_stats.get(&bundle_path) else {
            continue;
        };
        if is_claimed_or_overlapping(&bundle_path, &claimed) {
            continue;
        }
        let Some(info) = read_mac_bundle(&bundle_path) else {
            continue;
        };

        claimed.insert(bundle_path.clone());
        let mut folders = vec![AppFolder {
            label: classify_macos_folder_role(&bundle_path),
            path: bundle_path.clone(),
            bytes: st.bytes,
            disk_bytes: st.disk_bytes,
            file_count: st.file_count,
        }];

        let tokens = app_tokens(&info.name, "");
        let app_norm = normalize_app_key(&info.name);
        let bid_lower = info.bundle_id.to_ascii_lowercase();

        for (cand_path, cst) in &support_dirs {
            if is_claimed_or_overlapping(cand_path, &claimed) {
                continue;
            }
            let fname = cand_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let flower = fname.to_ascii_lowercase();
            let fnorm = normalize_app_key(fname);

            let bid_match = !bid_lower.is_empty() && (flower == bid_lower || flower.contains(&bid_lower));
            let name_match = (!app_norm.is_empty() && fnorm == app_norm)
                || (!tokens.is_empty() && tokens.iter().all(|t| flower.contains(t)));

            if bid_match || name_match {
                claimed.insert(cand_path.clone());
                folders.push(AppFolder {
                    label: classify_macos_folder_role(cand_path),
                    path: cand_path.clone(),
                    bytes: cst.bytes,
                    disk_bytes: cst.disk_bytes,
                    file_count: cst.file_count,
                });
            }
        }

        folders.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        let total_bytes: u64 = folders.iter().map(|f| f.bytes).sum();
        let total_disk_bytes: u64 = folders.iter().map(|f| f.disk_bytes).sum();

        let icon = info.icon_file.as_deref().and_then(|name| {
            let res_dir = bundle_path.join("Contents").join("Resources");
            let candidate = if name.ends_with(".icns") {
                res_dir.join(name)
            } else {
                res_dir.join(format!("{}.icns", name))
            };
            if candidate.is_file() {
                crate::icons::extract_icns_rgba(&candidate)
            } else {
                None
            }
        });

        let publisher = info
            .bundle_id
            .split('.')
            .nth(1)
            .map(|s| s.to_string())
            .unwrap_or_else(|| "macOS App".to_string());

        apps.push(AppEntry {
            id: next_id,
            name: info.name,
            publisher,
            version: info.version,
            total_bytes,
            total_disk_bytes,
            folders,
            icon,
            from_registry: true,
        });
        next_id += 1;
    }

    // Unclaimed heavy Library / developer folders (~/.cargo, ~/.docker, Xcode DerivedData, etc.)
    let mut unclaimed: Vec<(PathBuf, FolderStats)> = support_dirs
        .into_iter()
        .filter(|(p, st)| st.bytes >= 15 * 1024 * 1024 && !is_claimed_or_overlapping(p, &claimed))
        .collect();

    if let Ok(home) = std::env::var("HOME") {
        let hp = PathBuf::from(home);
        for (p, st) in &raw.folder_stats {
            if st.bytes >= 25 * 1024 * 1024
                && p.parent() == Some(hp.as_path())
                && !is_claimed_or_overlapping(p, &claimed)
            {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.starts_with('.') {
                    unclaimed.push((p.clone(), st.clone()));
                }
            }
        }
    }

    unclaimed.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes));
    for (p, st) in unclaimed {
        if is_claimed_or_overlapping(&p, &claimed) {
            continue;
        }
        claimed.insert(p.clone());
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Carpeta")
            .to_string();
        apps.push(AppEntry {
            id: next_id,
            name,
            publisher: "Detectado en disco".to_string(),
            version: String::new(),
            total_bytes: st.bytes,
            total_disk_bytes: st.disk_bytes,
            folders: vec![AppFolder {
                label: classify_macos_folder_role(&p),
                path: p,
                bytes: st.bytes,
                disk_bytes: st.disk_bytes,
                file_count: st.file_count,
            }],
            icon: None,
            from_registry: false,
        });
        next_id += 1;
    }

    apps.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    apps
}

// ---------------------------------------------------------------------------
// Linux App Discovery (.desktop entries + /opt, Flatpak, Snap, ~/.local/share, ~/.cache)
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
struct LinuxDesktopApp {
    name: String,
    exec: String,
    icon: String,
    desktop_id: String,
}

#[cfg(target_os = "linux")]
fn read_linux_desktop_apps() -> Vec<LinuxDesktopApp> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/snapd/desktop/applications"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }

    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut in_main = false;
            let mut name = String::new();
            let mut exec = String::new();
            let mut icon = String::new();
            let mut no_display = false;

            for line in content.lines() {
                let l = line.trim();
                if l.starts_with('[') {
                    in_main = l == "[Desktop Entry]";
                    continue;
                }
                if !in_main || l.is_empty() || l.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = l.split_once('=') {
                    match k.trim() {
                        "Name" if name.is_empty() => name = v.trim().to_string(),
                        "Exec" if exec.is_empty() => exec = v.trim().to_string(),
                        "Icon" if icon.is_empty() => icon = v.trim().to_string(),
                        "NoDisplay" if v.trim().eq_ignore_ascii_case("true") => {
                            no_display = true;
                        }
                        _ => {}
                    }
                }
            }

            if no_display || name.is_empty() {
                continue;
            }
            let key = normalize_app_key(&name);
            if !seen.insert(key) {
                continue;
            }
            let desktop_id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            out.push(LinuxDesktopApp {
                name,
                exec,
                icon,
                desktop_id,
            });
        }
    }

    out
}

#[cfg(target_os = "linux")]
fn classify_linux_folder_role(path: &Path) -> String {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    if lower.starts_with("/opt/") {
        "Instalación (/opt)".to_string()
    } else if lower.contains("/.var/app/") {
        "Aplicación Flatpak (~/.var/app)".to_string()
    } else if lower.contains("/snap/") {
        "Paquete Snap (~/snap)".to_string()
    } else if lower.contains("/.local/share/") {
        "Datos de usuario (~/.local/share)".to_string()
    } else if lower.contains("/.config/") {
        "Configuración (~/.config)".to_string()
    } else if lower.contains("/.cache/") {
        "Caché temporal (~/.cache)".to_string()
    } else {
        "Carpeta del programa".to_string()
    }
}

#[cfg(target_os = "linux")]
fn discover_apps_linux(raw: &RawScanData) -> Vec<AppEntry> {
    let mut candidate_dirs: Vec<(PathBuf, FolderStats)> = Vec::new();
    for (p, st) in &raw.folder_stats {
        if st.bytes < 100 * 1024 {
            continue;
        }
        if let Some(parent) = p.parent() {
            let pl = parent.to_string_lossy().to_ascii_lowercase();
            if pl == "/opt"
                || pl.ends_with("/.local/share")
                || pl.ends_with("/.config")
                || pl.ends_with("/.cache")
                || pl.ends_with("/.var/app")
                || pl.ends_with("/snap")
            {
                candidate_dirs.push((p.clone(), st.clone()));
            }
        }
    }

    let desktop_apps = read_linux_desktop_apps();
    let mut claimed: HashSet<PathBuf> = HashSet::new();
    let mut apps: Vec<AppEntry> = Vec::new();
    let mut next_id: usize = 1;

    for dapp in desktop_apps {
        let mut matched: Vec<AppFolder> = Vec::new();
        let tokens = app_tokens(&dapp.name, "");
        let app_norm = normalize_app_key(&dapp.name);
        let did_lower = dapp.desktop_id.to_ascii_lowercase();
        let exec_bin = dapp
            .exec
            .split_whitespace()
            .next()
            .and_then(|s| Path::new(s).file_stem().and_then(|x| x.to_str()))
            .unwrap_or("")
            .to_ascii_lowercase();

        for (cand_path, st) in &candidate_dirs {
            if is_claimed_or_overlapping(cand_path, &claimed) {
                continue;
            }
            let fname = cand_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let flower = fname.to_ascii_lowercase();
            let fnorm = normalize_app_key(fname);

            let id_match = (!did_lower.is_empty() && flower == did_lower)
                || (!exec_bin.is_empty() && exec_bin.len() >= 3 && flower == exec_bin);
            let name_match = (!app_norm.is_empty() && fnorm == app_norm)
                || (!tokens.is_empty() && tokens.iter().all(|t| flower.contains(t)));

            if id_match || name_match {
                claimed.insert(cand_path.clone());
                matched.push(AppFolder {
                    label: classify_linux_folder_role(cand_path),
                    path: cand_path.clone(),
                    bytes: st.bytes,
                    disk_bytes: st.disk_bytes,
                    file_count: st.file_count,
                });
            }
        }

        if matched.is_empty() {
            continue;
        }
        matched.sort_by(|a, b| b.bytes.cmp(&a.bytes));
        let total_bytes: u64 = matched.iter().map(|f| f.bytes).sum();
        let total_disk_bytes: u64 = matched.iter().map(|f| f.disk_bytes).sum();
        if total_bytes < 1024 * 1024 {
            continue;
        }

        let icon = crate::icons::extract_linux_icon_rgba(&dapp.icon);
        apps.push(AppEntry {
            id: next_id,
            name: dapp.name,
            publisher: "Aplicación Linux".to_string(),
            version: String::new(),
            total_bytes,
            total_disk_bytes,
            folders: matched,
            icon,
            from_registry: true,
        });
        next_id += 1;
    }

    let mut unclaimed: Vec<(PathBuf, FolderStats)> = candidate_dirs
        .into_iter()
        .filter(|(p, st)| st.bytes >= 15 * 1024 * 1024 && !is_claimed_or_overlapping(p, &claimed))
        .collect();

    if let Ok(home) = std::env::var("HOME") {
        let hp = PathBuf::from(home);
        for (p, st) in &raw.folder_stats {
            if st.bytes >= 25 * 1024 * 1024
                && p.parent() == Some(hp.as_path())
                && !is_claimed_or_overlapping(p, &claimed)
            {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name.starts_with('.')
                    && !matches!(name, ".local" | ".config" | ".cache" | ".var")
                {
                    unclaimed.push((p.clone(), st.clone()));
                }
            }
        }
    }

    unclaimed.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes));
    for (p, st) in unclaimed {
        if is_claimed_or_overlapping(&p, &claimed) {
            continue;
        }
        claimed.insert(p.clone());
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Software")
            .to_string();
        let icon = crate::icons::extract_linux_icon_rgba(&name.to_ascii_lowercase());
        apps.push(AppEntry {
            id: next_id,
            name,
            publisher: "Detectado en disco".to_string(),
            version: String::new(),
            total_bytes: st.bytes,
            total_disk_bytes: st.disk_bytes,
            folders: vec![AppFolder {
                label: classify_linux_folder_role(&p),
                path: p,
                bytes: st.bytes,
                disk_bytes: st.disk_bytes,
                file_count: st.file_count,
            }],
            icon,
            from_registry: false,
        });
        next_id += 1;
    }

    apps.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    apps
}

// ---------------------------------------------------------------------------
// Cross-platform User Folder Shortcuts
// ---------------------------------------------------------------------------

fn build_user_shortcuts(raw: &RawScanData) -> Vec<UserFolderShortcut> {
    let mut shortcuts = Vec::new();
    let mut seen = HashSet::new();

    #[cfg(windows)]
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        let up = PathBuf::from(userprofile);
        let candidates = [
            ("Descargas (Downloads)", up.join("Downloads")),
            ("Documentos (Documents)", up.join("Documents")),
            ("Escritorio (Desktop)", up.join("Desktop")),
            ("Videos", up.join("Videos")),
            ("Imágenes (Pictures)", up.join("Pictures")),
            ("Música (Music)", up.join("Music")),
            ("OneDrive", up.join("OneDrive")),
            ("AppData (Caché y Datos)", up.join("AppData")),
        ];

        for (label, path) in candidates {
            if let Some(st) = raw.folder_stats.get(&path) {
                seen.insert(path.clone());
                shortcuts.push(UserFolderShortcut {
                    label: label.to_string(),
                    path,
                    bytes: st.bytes,
                    disk_bytes: st.disk_bytes,
                });
            }
        }
    }

    #[cfg(not(windows))]
    if let Ok(home) = std::env::var("HOME") {
        let hp = PathBuf::from(home);
        let mut candidates = vec![
            ("Descargas (Downloads)", hp.join("Downloads")),
            ("Documentos (Documents)", hp.join("Documents")),
            ("Escritorio (Desktop)", hp.join("Desktop")),
            ("Imágenes (Pictures)", hp.join("Pictures")),
            ("Música (Music)", hp.join("Music")),
        ];
        #[cfg(target_os = "macos")]
        {
            candidates.push(("Películas (Movies)", hp.join("Movies")));
            candidates.push(("Library (Caché y Datos)", hp.join("Library")));
        }
        #[cfg(target_os = "linux")]
        {
            candidates.push(("Vídeos (Videos)", hp.join("Videos")));
            candidates.push(("Datos (.local)", hp.join(".local")));
            candidates.push(("Caché (.cache)", hp.join(".cache")));
        }

        for (label, path) in candidates {
            if let Some(st) = raw.folder_stats.get(&path) {
                seen.insert(path.clone());
                shortcuts.push(UserFolderShortcut {
                    label: label.to_string(),
                    path,
                    bytes: st.bytes,
                    disk_bytes: st.disk_bytes,
                });
            }
        }
    }

    if let Ok(entries) = std::fs::read_dir(&raw.root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && !seen.contains(&p) {
                if let Some(st) = raw.folder_stats.get(&p) {
                    if st.bytes > 0 {
                        let name = p
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Carpeta")
                            .to_string();
                        shortcuts.push(UserFolderShortcut {
                            label: name,
                            path: p,
                            bytes: st.bytes,
                            disk_bytes: st.disk_bytes,
                        });
                    }
                }
            }
        }
    }

    shortcuts.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    shortcuts
}
