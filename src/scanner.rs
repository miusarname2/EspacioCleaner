use crate::model::{
    CategoryStats, DriveInfo, FileCategory, FileEntryInfo, FolderStats, RawScanData, ScanControl,
};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW, GetVolumeInformationW,
};
use windows::core::PCWSTR;

const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOVABLE: u32 = 2;

const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

const MIN_RECORDED_FOLDER_BYTES: u64 = 512 * 1024; // 512 KB
const MIN_HEAVY_FILE_BYTES: u64 = 10 * 1024 * 1024; // 10 MB
const MIN_PDF_BYTES: u64 = 50 * 1024; // 50 KB
const MIN_DUP_CANDIDATE_BYTES: u64 = 512 * 1024; // 512 KB

/// Lists connected local and removable Windows drives with space information.
pub fn list_drives() -> Vec<DriveInfo> {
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
            self.categories[i].count += other.categories[i].count;
        }
        self.heavy_files.extend(other.heavy_files);
        self.pdf_files.extend(other.pdf_files);
        self.dup_candidates.extend(other.dup_candidates);
        self.skipped_dirs += other.skipped_dirs;
    }
}

fn is_system_excluded_for_dups(path: &Path) -> bool {
    let s = path.to_string_lossy();
    let lower = s.to_ascii_lowercase();
    lower.contains("\\windows\\")
        || lower.contains("\\$recycle.bin\\")
        || lower.contains("\\system volume information\\")
        || lower.contains("\\winsxs\\")
}

fn is_important_app_parent(path: &Path) -> bool {
    if let Some(parent) = path.parent() {
        let p = parent.to_string_lossy().to_ascii_lowercase();
        return p.ends_with("\\program files")
            || p.ends_with("\\program files (x86)")
            || p.ends_with("\\programdata")
            || p.ends_with("\\appdata\\local")
            || p.ends_with("\\appdata\\roaming")
            || p.ends_with("\\appdata\\locallow")
            || p.ends_with("\\users");
    }
    false
}

fn scan_dir_recursive(
    dir: &Path,
    depth: usize,
    control: &ScanControl,
    acc: &mut LocalAcc,
) -> (u64, u64, u64) {
    if control.is_cancelled() {
        return (0, 0, 0);
    }

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => {
            acc.skipped_dirs += 1;
            return (0, 0, 0);
        }
    };

    let dir_count_now = control.dirs_scanned.fetch_add(1, Ordering::Relaxed);
    if dir_count_now % 150 == 0 {
        if let Ok(mut guard) = control.current_path.try_lock() {
            *guard = dir.to_string_lossy().to_string();
        }
    }

    let mut local_bytes: u64 = 0;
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

        // Never follow symlinks or Windows directory junctions (prevents loops and double-counting).
        if ft.is_symlink() {
            continue;
        }

        let path = entry.path();

        if ft.is_dir() {
            subdirs.push(path);
        } else if ft.is_file() {
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let size = meta.len();
            let attrs = meta.file_attributes();

            local_bytes += size;
            local_files += 1;

            control.files_scanned.fetch_add(1, Ordering::Relaxed);
            control.bytes_scanned.fetch_add(size, Ordering::Relaxed);

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let cat = FileCategory::from_extension(&ext);
            let idx = cat as usize;
            acc.categories[idx].bytes += size;
            acc.categories[idx].count += 1;

            let is_cloud_placeholder = (attrs
                & (FILE_ATTRIBUTE_OFFLINE
                    | FILE_ATTRIBUTE_RECALL_ON_OPEN
                    | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
                != 0;

            let need_entry = size >= MIN_HEAVY_FILE_BYTES
                || (cat == FileCategory::Pdf && size >= MIN_PDF_BYTES)
                || (!skip_dup_subtree && !is_cloud_placeholder && size >= MIN_DUP_CANDIDATE_BYTES);

            if need_entry {
                let name = entry.file_name().to_string_lossy().to_string();
                let info = FileEntryInfo {
                    name,
                    path,
                    size,
                    extension: ext,
                    category: cat,
                };
                if info.size >= MIN_HEAVY_FILE_BYTES {
                    acc.heavy_files.push(info.clone());
                }
                if cat == FileCategory::Pdf && info.size >= MIN_PDF_BYTES {
                    acc.pdf_files.push(info.clone());
                }
                if !skip_dup_subtree
                    && !is_cloud_placeholder
                    && info.size >= MIN_DUP_CANDIDATE_BYTES
                {
                    acc.dup_candidates.push(info);
                }
            }
        }
    }

    if depth <= 5 && subdirs.len() > 1 && !control.is_cancelled() {
        let results: Vec<((u64, u64, u64), LocalAcc)> = subdirs
            .into_par_iter()
            .map(|sub| {
                let mut child_acc = LocalAcc::default();
                let counts = scan_dir_recursive(&sub, depth + 1, control, &mut child_acc);
                (counts, child_acc)
            })
            .collect();

        for ((b, f, d), child_acc) in results {
            local_bytes += b;
            local_files += f;
            local_dirs += d;
            acc.merge(child_acc);
        }
    } else {
        for sub in subdirs {
            if control.is_cancelled() {
                break;
            }
            let (b, f, d) = scan_dir_recursive(&sub, depth + 1, control, acc);
            local_bytes += b;
            local_files += f;
            local_dirs += d;
        }
    }

    if depth <= 4 || local_bytes >= MIN_RECORDED_FOLDER_BYTES || is_important_app_parent(dir) {
        acc.folder_stats.insert(
            dir.to_path_buf(),
            FolderStats {
                bytes: local_bytes,
                file_count: local_files,
            },
        );
    }

    (local_bytes, local_files, local_dirs)
}

pub fn scan_directory(root: &Path, control: &ScanControl) -> Option<RawScanData> {
    let start = Instant::now();
    if let Ok(mut guard) = control.phase_label.lock() {
        *guard = format!("Escaneando {}...", root.display());
    }

    let mut acc = LocalAcc::default();
    let (total_bytes, total_files, total_dirs) = scan_dir_recursive(root, 0, control, &mut acc);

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
        assert_eq!(raw.pdf_files.len(), 1);
        assert_eq!(raw.pdf_files[0].name, "archivo_prueba.pdf");

        let _ = fs::remove_dir_all(&root);
    }
}
