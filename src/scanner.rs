use crate::model::{
    CategoryStats, DriveInfo, FileCategory, FileEntryInfo, FolderStats, RawScanData, ScanControl,
};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;
#[cfg(windows)]
use windows::Win32::Foundation::GetLastError;
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::{
    GetCompressedFileSizeW, GetDiskFreeSpaceExW, GetDiskFreeSpaceW, GetDriveTypeW,
    GetLogicalDriveStringsW, GetVolumeInformationW,
};
#[cfg(windows)]
use windows::core::PCWSTR;

#[cfg(windows)]
const DRIVE_FIXED: u32 = 3;
#[cfg(windows)]
const DRIVE_REMOVABLE: u32 = 2;

#[cfg(windows)]
const FILE_ATTRIBUTE_COMPRESSED: u32 = 0x0000_0800;
#[cfg(windows)]
const FILE_ATTRIBUTE_SPARSE_FILE: u32 = 0x0000_0200;
#[cfg(windows)]
const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
#[cfg(windows)]
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
#[cfg(windows)]
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

const MIN_RECORDED_FOLDER_BYTES: u64 = 512 * 1024; // 512 KB
const MIN_HEAVY_FILE_BYTES: u64 = 10 * 1024 * 1024; // 10 MB
const MIN_PDF_BYTES: u64 = 50 * 1024; // 50 KB
const MIN_DUP_CANDIDATE_BYTES: u64 = 512 * 1024; // 512 KB

/// Lists connected local and removable storage volumes across Windows, macOS, and Linux.
pub fn list_drives() -> Vec<DriveInfo> {
    #[cfg(windows)]
    {
        list_drives_windows()
    }
    #[cfg(not(windows))]
    {
        list_drives_unix()
    }
}

#[cfg(windows)]
fn list_drives_windows() -> Vec<DriveInfo> {
    let mut buf = vec![0u16; 512];
    let len = unsafe { GetLogicalDriveStringsW(Some(&mut buf)) } as usize;
    if len == 0 {
        return vec![DriveInfo {
            letter: "C:".to_string(),
            path: PathBuf::from("C:\\"),
            label: "Sistema".to_string(),
            total_bytes: 0,
            free_bytes: 0,
        }];
    }

    let mut drives = Vec::new();
    let slice = &buf[..len.min(buf.len())];
    for part in slice.split(|&c| c == 0) {
        if part.is_empty() {
            continue;
        }
        let drive_str = String::from_utf16_lossy(part);
        let mut wide: Vec<u16> = part.to_vec();
        wide.push(0);

        let dtype = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
        if dtype != DRIVE_FIXED && dtype != DRIVE_REMOVABLE {
            continue;
        }

        let mut total_bytes: u64 = 0;
        let mut free_bytes: u64 = 0;
        let _ = unsafe {
            GetDiskFreeSpaceExW(
                PCWSTR(wide.as_ptr()),
                None,
                Some(&mut total_bytes),
                Some(&mut free_bytes),
            )
        };

        let mut vol_name = vec![0u16; 260];
        let label = unsafe {
            if GetVolumeInformationW(
                PCWSTR(wide.as_ptr()),
                Some(&mut vol_name),
                None,
                None,
                None,
                None,
            )
            .is_ok()
            {
                let end = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
                String::from_utf16_lossy(&vol_name[..end])
            } else {
                String::new()
            }
        };

        let letter = drive_str.trim_end_matches('\\').to_string();
        drives.push(DriveInfo {
            letter,
            path: PathBuf::from(&drive_str),
            label,
            total_bytes,
            free_bytes,
        });
    }

    drives
}

#[cfg(not(windows))]
fn list_drives_unix() -> Vec<DriveInfo> {
    let mut drives = Vec::new();
    let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else {
        return vec![DriveInfo {
            letter: "/".to_string(),
            path: PathBuf::from("/"),
            label: "Raíz del sistema".to_string(),
            total_bytes: 0,
            free_bytes: 0,
        }];
    };

    #[cfg(target_os = "macos")]
    let mut data_volume_stats: Option<(u64, u64)> = None;
    #[cfg(target_os = "macos")]
    {
        for disk in &disks {
            if disk.mount_point() == Path::new("/System/Volumes/Data") {
                data_volume_stats = Some((disk.total_space(), disk.available_space()));
                break;
            }
        }
    }

    let mut seen_mounts = std::collections::HashSet::new();
    for disk in &disks {
        let mount = disk.mount_point();
        let mount_str = mount.to_string_lossy();

        if mount_str.starts_with("/proc")
            || mount_str.starts_with("/sys")
            || mount_str.starts_with("/dev")
            || mount_str.starts_with("/run")
            || mount_str.starts_with("/snap")
            || mount_str.starts_with("/boot")
            || mount_str.starts_with("/System/Volumes")
            || mount_str.starts_with("/private/var/vm")
        {
            continue;
        }

        let fs_name = disk.file_system().to_string_lossy().to_ascii_lowercase();
        if matches!(
            fs_name.as_str(),
            "tmpfs" | "devtmpfs" | "squashfs" | "overlay" | "proc" | "sysfs" | "devfs" | "autofs"
        ) {
            continue;
        }

        if disk.total_space() == 0 || !seen_mounts.insert(mount.to_path_buf()) {
            continue;
        }

        #[cfg(not(target_os = "macos"))]
        let (total_bytes, free_bytes) = (disk.total_space(), disk.available_space());
        #[cfg(target_os = "macos")]
        let (mut total_bytes, mut free_bytes) = (disk.total_space(), disk.available_space());
        #[cfg(target_os = "macos")]
        if mount == Path::new("/") {
            if let Some((dt, df)) = data_volume_stats {
                total_bytes = dt;
                free_bytes = df;
            }
        }

        let raw_name = disk.name().to_string_lossy().trim().to_string();
        let label = if mount == Path::new("/") {
            if raw_name.is_empty() {
                "Volumen principal".to_string()
            } else {
                raw_name
            }
        } else {
            mount
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
                .unwrap_or(raw_name)
        };

        drives.push(DriveInfo {
            letter: mount_str.to_string(),
            path: mount.to_path_buf(),
            label,
            total_bytes,
            free_bytes,
        });
    }

    if drives.is_empty() {
        drives.push(DriveInfo {
            letter: "/".to_string(),
            path: PathBuf::from("/"),
            label: "Raíz del sistema".to_string(),
            total_bytes: 0,
            free_bytes: 0,
        });
    }

    drives
}

#[cfg(windows)]
fn volume_cluster_size(root: &Path) -> u64 {
    let s = root.to_string_lossy();
    let root_str = if s.len() >= 2 && s.as_bytes()[1] == b':' {
        format!("{}\\", &s[..2])
    } else {
        s.to_string()
    };
    let mut wide: Vec<u16> = root_str.encode_utf16().collect();
    wide.push(0);

    let mut spc: u32 = 0;
    let mut bps: u32 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceW(
            PCWSTR(wide.as_ptr()),
            Some(&mut spc),
            Some(&mut bps),
            None,
            None,
        )
    };
    if ok.is_ok() && spc > 0 && bps > 0 {
        (spc as u64) * (bps as u64)
    } else {
        4096
    }
}

#[cfg(windows)]
fn actual_disk_size(path: &Path, meta: &fs::Metadata, logical: u64, cluster_size: u64) -> u64 {
    let attrs = meta.file_attributes();
    let is_cloud = (attrs
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
        != 0;
    if is_cloud {
        return 0;
    }

    if (attrs & (FILE_ATTRIBUTE_COMPRESSED | FILE_ATTRIBUTE_SPARSE_FILE)) != 0 {
        let mut wide: Vec<u16> = path.as_os_str().to_string_lossy().encode_utf16().collect();
        wide.push(0);
        let mut high: u32 = 0;
        let low = unsafe { GetCompressedFileSizeW(PCWSTR(wide.as_ptr()), Some(&mut high)) };
        if low != u32::MAX || unsafe { GetLastError().0 } == 0 {
            return ((high as u64) << 32) | (low as u64);
        }
    }

    if logical == 0 {
        0
    } else {
        logical.div_ceil(cluster_size) * cluster_size
    }
}

#[cfg(unix)]
fn actual_disk_size(_path: &Path, meta: &fs::Metadata, _logical: u64, _cluster_size: u64) -> u64 {
    meta.blocks().saturating_mul(512)
}

#[cfg(not(any(windows, unix)))]
fn actual_disk_size(_path: &Path, _meta: &fs::Metadata, logical: u64, cluster_size: u64) -> u64 {
    if logical == 0 {
        0
    } else {
        logical.div_ceil(cluster_size) * cluster_size
    }
}

#[derive(Default)]
struct LocalAcc {
    folder_stats: HashMap<PathBuf, FolderStats>,
    categories: [CategoryStats; 8],
    heavy_files: Vec<FileEntryInfo>,
    pdf_files: Vec<FileEntryInfo>,
    dup_candidates: Vec<FileEntryInfo>,
    skipped_dirs: u64,
}

impl LocalAcc {
    fn merge(&mut self, other: LocalAcc) {
        self.folder_stats.extend(other.folder_stats);
        for i in 0..8 {
            self.categories[i].bytes += other.categories[i].bytes;
            self.categories[i].disk_bytes += other.categories[i].disk_bytes;
            self.categories[i].count += other.categories[i].count;
        }
        self.heavy_files.extend(other.heavy_files);
        self.pdf_files.extend(other.pdf_files);
        self.dup_candidates.extend(other.dup_candidates);
        self.skipped_dirs += other.skipped_dirs;
    }
}

fn should_skip_virtual_dir(path: &Path) -> bool {
    #[cfg(target_os = "linux")]
    {
        let s = path.to_string_lossy();
        return matches!(
            s.as_ref(),
            "/proc" | "/sys" | "/dev" | "/run" | "/lost+found"
        ) || s.starts_with("/proc/")
            || s.starts_with("/sys/")
            || s.starts_with("/dev/");
    }

    #[cfg(target_os = "macos")]
    {
        let s = path.to_string_lossy();
        return s == "/dev"
            || s == "/net"
            || s == "/System/Volumes"
            || s.starts_with("/dev/");
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = path;
        false
    }
}

fn is_system_excluded_for_dups(path: &Path) -> bool {
    let lower = path.to_string_lossy().to_ascii_lowercase();

    #[cfg(windows)]
    {
        lower.contains("\\windows\\")
            || lower.contains("\\$recycle.bin\\")
            || lower.contains("\\system volume information\\")
            || lower.contains("\\winsxs\\")
    }

    #[cfg(target_os = "macos")]
    {
        lower.starts_with("/system/")
            || lower.contains("/.trash/")
            || lower.starts_with("/private/var/vm/")
            || lower.starts_with("/usr/")
    }

    #[cfg(target_os = "linux")]
    {
        lower.starts_with("/proc/")
            || lower.starts_with("/sys/")
            || lower.starts_with("/dev/")
            || lower.starts_with("/usr/")
            || lower.starts_with("/snap/")
            || lower.contains("/.local/share/trash/")
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = lower;
        false
    }
}

fn is_important_app_parent(path: &Path) -> bool {
    if let Some(parent) = path.parent() {
        let p = parent.to_string_lossy().to_ascii_lowercase();
        #[cfg(windows)]
        {
            return p.ends_with("\\program files")
                || p.ends_with("\\program files (x86)")
                || p.ends_with("\\programdata")
                || p.ends_with("\\appdata\\local")
                || p.ends_with("\\appdata\\roaming")
                || p.ends_with("\\appdata\\locallow")
                || p.ends_with("\\users")
                || p.contains("\\appdata\\local\\")
                || p.contains("\\.cargo")
                || p.contains("\\mozilla\\firefox");
        }
        #[cfg(target_os = "macos")]
        {
            return p.ends_with("/applications")
                || p.ends_with("/library/application support")
                || p.ends_with("/library/caches")
                || p.ends_with("/library/containers")
                || p.contains("/library/caches/")
                || p.contains("/.cargo")
                || p == "/users";
        }
        #[cfg(target_os = "linux")]
        {
            return p == "/opt"
                || p == "/usr/share"
                || p.ends_with("/.local/share")
                || p.ends_with("/.config")
                || p.ends_with("/.cache")
                || p.ends_with("/.var/app")
                || p.ends_with("/snap")
                || p.contains("/.cache/")
                || p.contains("/.cargo")
                || p == "/home";
        }
        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        {
            let _ = p;
            return false;
        }
    }
    false
}

fn is_cloud_placeholder(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        let attrs = meta.file_attributes();
        (attrs
            & (FILE_ATTRIBUTE_OFFLINE
                | FILE_ATTRIBUTE_RECALL_ON_OPEN
                | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
            != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

fn scan_dir_recursive(
    dir: &Path,
    depth: usize,
    cluster_size: u64,
    control: &ScanControl,
    acc: &mut LocalAcc,
) -> (u64, u64, u64, u64) {
    if control.is_cancelled() || should_skip_virtual_dir(dir) {
        return (0, 0, 0, 0);
    }

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => {
            acc.skipped_dirs += 1;
            return (0, 0, 0, 0);
        }
    };

    let dir_count_now = control.dirs_scanned.fetch_add(1, Ordering::Relaxed);
    if dir_count_now % 150 == 0 {
        if let Ok(mut guard) = control.current_path.try_lock() {
            *guard = dir.to_string_lossy().to_string();
        }
    }

    let mut local_bytes: u64 = 0;
    let mut local_disk_bytes: u64 = 0;
    let mut local_files: u64 = 0;
    let mut local_dirs: u64 = 1;
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let skip_dup_subtree = is_system_excluded_for_dups(dir);

    for entry_res in entries {
        if control.is_cancelled() {
            break;
        }
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };

        let ft = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };

        if ft.is_symlink() {
            continue;
        }

        let path = entry.path();

        if ft.is_dir() {
            if !should_skip_virtual_dir(&path) {
                subdirs.push(path);
            }
        } else if ft.is_file() {
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let size = meta.len();
            let disk_size = actual_disk_size(&path, &meta, size, cluster_size);

            local_bytes += size;
            local_disk_bytes += disk_size;
            local_files += 1;

            control.files_scanned.fetch_add(1, Ordering::Relaxed);
            control.bytes_scanned.fetch_add(size, Ordering::Relaxed);
            control
                .disk_bytes_scanned
                .fetch_add(disk_size, Ordering::Relaxed);

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let cat = FileCategory::from_extension(&ext);
            let idx = cat as usize;
            acc.categories[idx].bytes += size;
            acc.categories[idx].disk_bytes += disk_size;
            acc.categories[idx].count += 1;

            let cloud_only = is_cloud_placeholder(&meta);

            let need_entry = size >= MIN_HEAVY_FILE_BYTES
                || (cat == FileCategory::Pdf && size >= MIN_PDF_BYTES)
                || (!skip_dup_subtree && !cloud_only && size >= MIN_DUP_CANDIDATE_BYTES);

            if need_entry {
                let name = entry.file_name().to_string_lossy().to_string();
                let info = FileEntryInfo {
                    name,
                    path,
                    size,
                    disk_size,
                    extension: ext,
                    category: cat,
                };
                if info.size >= MIN_HEAVY_FILE_BYTES {
                    acc.heavy_files.push(info.clone());
                }
                if cat == FileCategory::Pdf && info.size >= MIN_PDF_BYTES {
                    acc.pdf_files.push(info.clone());
                }
                if !skip_dup_subtree && !cloud_only && info.size >= MIN_DUP_CANDIDATE_BYTES {
                    acc.dup_candidates.push(info);
                }
            }
        }
    }

    if depth <= 5 && subdirs.len() > 1 && !control.is_cancelled() {
        let results: Vec<((u64, u64, u64, u64), LocalAcc)> = subdirs
            .into_par_iter()
            .map(|sub| {
                let mut child_acc = LocalAcc::default();
                let counts =
                    scan_dir_recursive(&sub, depth + 1, cluster_size, control, &mut child_acc);
                (counts, child_acc)
            })
            .collect();

        for ((b, db, f, d), child_acc) in results {
            local_bytes += b;
            local_disk_bytes += db;
            local_files += f;
            local_dirs += d;
            acc.merge(child_acc);
        }
    } else {
        for sub in subdirs {
            if control.is_cancelled() {
                break;
            }
            let (b, db, f, d) = scan_dir_recursive(&sub, depth + 1, cluster_size, control, acc);
            local_bytes += b;
            local_disk_bytes += db;
            local_files += f;
            local_dirs += d;
        }
    }

    if depth <= 5 || local_bytes >= MIN_RECORDED_FOLDER_BYTES || is_important_app_parent(dir) {
        acc.folder_stats.insert(
            dir.to_path_buf(),
            FolderStats {
                bytes: local_bytes,
                disk_bytes: local_disk_bytes,
                file_count: local_files,
            },
        );
    }

    (local_bytes, local_disk_bytes, local_files, local_dirs)
}

pub fn scan_directory(root: &Path, control: &ScanControl) -> Option<RawScanData> {
    let start = Instant::now();
    if let Ok(mut guard) = control.phase_label.lock() {
        *guard = format!("Escaneando {}...", root.display());
    }

    #[cfg(windows)]
    let cluster_size = volume_cluster_size(root);
    #[cfg(not(windows))]
    let cluster_size = 4096;

    let mut acc = LocalAcc::default();
    let (total_bytes, total_disk_bytes, total_files, total_dirs) =
        scan_dir_recursive(root, 0, cluster_size, control, &mut acc);

    if control.is_cancelled() {
        return None;
    }

    acc.heavy_files.sort_by(|a, b| b.size.cmp(&a.size));
    acc.heavy_files.truncate(400);

    acc.pdf_files.sort_by(|a, b| b.size.cmp(&a.size));
    acc.pdf_files.truncate(500);

    let mut categories = HashMap::new();
    for (i, cat) in FileCategory::ALL.iter().enumerate() {
        categories.insert(*cat, acc.categories[i].clone());
    }

    Some(RawScanData {
        root: root.to_path_buf(),
        total_bytes,
        total_disk_bytes,
        total_files,
        total_dirs,
        skipped_dirs: acc.skipped_dirs,
        duration_secs: start.elapsed().as_secs_f64(),
        folder_stats: acc.folder_stats,
        categories,
        heavy_files: acc.heavy_files,
        pdf_files: acc.pdf_files,
        dup_candidates: acc.dup_candidates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_list_drives_non_empty() {
        let drives = list_drives();
        assert!(!drives.is_empty());
    }

    #[test]
    fn test_scan_directory_counts_and_pdf() {
        let root = std::env::temp_dir().join("espacio_cleaner_test_scan");
        let _ = fs::remove_dir_all(&root);
        let sub = root.join("Documentos");
        fs::create_dir_all(&sub).unwrap();

        let pdf_path = sub.join("archivo_prueba.pdf");
        let pdf_data = vec![b'%'; 80 * 1024];
        fs::File::create(&pdf_path).unwrap().write_all(&pdf_data).unwrap();

        let txt_path = root.join("nota.txt");
        fs::File::create(&txt_path).unwrap().write_all(b"hola mundo").unwrap();

        let ctrl = ScanControl::new();
        let raw = scan_directory(&root, &ctrl).expect("scan should succeed");

        assert_eq!(raw.total_files, 2);
        assert_eq!(raw.total_bytes, (80 * 1024 + 10) as u64);
        assert!(raw.total_disk_bytes >= raw.total_bytes);
        assert_eq!(raw.pdf_files.len(), 1);
        assert_eq!(raw.pdf_files[0].name, "archivo_prueba.pdf");

        let _ = fs::remove_dir_all(&root);
    }
}
