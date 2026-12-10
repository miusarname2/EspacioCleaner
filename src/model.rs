use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub letter: String,
    pub path: PathBuf,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DriveInfo {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.free_bytes)
    }

    pub fn display_name(&self) -> String {
        if self.label.is_empty() {
            format!("Disco local ({})", self.letter)
        } else {
            format!("{} ({})", self.label, self.letter)
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScanControl {
    pub cancelled: Arc<AtomicBool>,
    pub files_scanned: Arc<AtomicU64>,
    pub dirs_scanned: Arc<AtomicU64>,
    pub bytes_scanned: Arc<AtomicU64>,
    pub disk_bytes_scanned: Arc<AtomicU64>,
    pub current_path: Arc<Mutex<String>>,
    pub phase_label: Arc<Mutex<String>>,
}

impl ScanControl {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            files_scanned: Arc::new(AtomicU64::new(0)),
            dirs_scanned: Arc::new(AtomicU64::new(0)),
            bytes_scanned: Arc::new(AtomicU64::new(0)),
            disk_bytes_scanned: Arc::new(AtomicU64::new(0)),
            current_path: Arc::new(Mutex::new(String::new())),
            phase_label: Arc::new(Mutex::new("Escaneando archivos...".to_string())),
        }
    }

    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn snapshot(&self) -> ProgressSnapshot {
        ProgressSnapshot {
            files: self
                .files_scanned
                .load(std::sync::atomic::Ordering::Relaxed),
            dirs: self.dirs_scanned.load(std::sync::atomic::Ordering::Relaxed),
            bytes: self
                .bytes_scanned
                .load(std::sync::atomic::Ordering::Relaxed),
            disk_bytes: self
                .disk_bytes_scanned
                .load(std::sync::atomic::Ordering::Relaxed),
            current_path: self
                .current_path
                .lock()
                .map(|s| s.clone())
                .unwrap_or_default(),
            phase: self
                .phase_label
                .lock()
                .map(|s| s.clone())
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProgressSnapshot {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub disk_bytes: u64,
    pub current_path: String,
    pub phase: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileCategory {
    Pdf,
    Documents,
    Videos,
    Images,
    Audio,
    InstallersAndArchives,
    CodeAndData,
    Other,
}

impl FileCategory {
    pub const ALL: [FileCategory; 8] = [
        FileCategory::Pdf,
        FileCategory::Documents,
        FileCategory::Videos,
        FileCategory::Images,
        FileCategory::Audio,
        FileCategory::InstallersAndArchives,
        FileCategory::CodeAndData,
        FileCategory::Other,
    ];

    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "pdf" => Self::Pdf,
            "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "csv" | "odt" | "ods"
            | "odp" | "rtf" | "md" | "epub" | "mobi" => Self::Documents,
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpeg" | "mpg"
            | "3gp" => Self::Videos,
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "raw" | "cr2" | "nef"
            | "psd" | "heic" | "ico" | "tif" | "tiff" | "avif" => Self::Images,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" => Self::Audio,
            "exe" | "msi" | "msix" | "appx" | "zip" | "rar" | "7z" | "tar" | "gz" | "xz"
            | "bz2" | "iso" | "cab" | "dmg" => Self::InstallersAndArchives,
            "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "c" | "cpp" | "h" | "hpp" | "java"
            | "cs" | "go" | "rb" | "php" | "html" | "css" | "json" | "xml" | "yaml" | "yml"
            | "toml" | "sql" | "db" | "sqlite" | "sqlite3" | "log" | "pdb" | "rlib" => {
                Self::CodeAndData
            }
            _ => Self::Other,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Pdf => "Archivos PDF",
            Self::Documents => "Documentos (Word, Excel, TXT...)",
            Self::Videos => "Videos y Películas",
            Self::Images => "Imágenes y Fotos",
            Self::Audio => "Audio y Música",
            Self::InstallersAndArchives => "Instaladores y Comprimidos (.exe, .zip, .iso)",
            Self::CodeAndData => "Código, Bases de Datos y Logs",
            Self::Other => "Otros archivos y recursos",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CategoryStats {
    pub bytes: u64,
    pub disk_bytes: u64,
    pub count: u64,
}

#[derive(Debug, Clone)]
pub struct FileEntryInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub disk_size: u64,
    pub extension: String,
    pub category: FileCategory,
}

#[derive(Debug, Clone)]
pub struct IconRgba {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct AppFolder {
    pub label: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub disk_bytes: u64,
    pub file_count: u64,
}

#[derive(Debug, Clone)]
pub struct AppEntry {
    pub id: usize,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub total_bytes: u64,
    pub total_disk_bytes: u64,
    pub folders: Vec<AppFolder>,
    pub icon: Option<IconRgba>,
    pub from_registry: bool,
}

#[derive(Debug, Clone)]
pub struct FolderStats {
    pub bytes: u64,
    pub disk_bytes: u64,
    pub file_count: u64,
}

#[derive(Debug, Clone)]
pub struct UserFolderShortcut {
    pub label: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub disk_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheCategory {
    Browser,
    PackageManager,
    Temporary,
}

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub name: String,
    pub category: CacheCategory,
    pub path: PathBuf,
    pub bytes: u64,
    pub disk_bytes: u64,
    pub file_count: u64,
}

#[derive(Debug, Clone)]
pub struct DuplicateGroup {
    pub file_size: u64,
    pub wasted_bytes: u64,
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct SimilarGroup {
    pub base_name: String,
    pub extension: String,
    pub total_bytes: u64,
    pub files: Vec<FileEntryInfo>,
}

#[derive(Debug, Clone)]
pub struct RawScanData {
    pub root: PathBuf,
    pub total_bytes: u64,
    pub total_disk_bytes: u64,
    pub total_files: u64,
    pub total_dirs: u64,
    pub skipped_dirs: u64,
    pub duration_secs: f64,
    pub folder_stats: HashMap<PathBuf, FolderStats>,
    pub categories: HashMap<FileCategory, CategoryStats>,
    pub heavy_files: Vec<FileEntryInfo>,
    pub pdf_files: Vec<FileEntryInfo>,
    pub dup_candidates: Vec<FileEntryInfo>,
}

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub root: PathBuf,
    pub total_bytes: u64,
    pub total_disk_bytes: u64,
    pub total_files: u64,
    pub total_dirs: u64,
    pub skipped_dirs: u64,
    pub duration_secs: f64,
    pub apps: Vec<AppEntry>,
    pub caches: Vec<CacheEntry>,
    pub folder_stats: HashMap<PathBuf, FolderStats>,
    pub user_shortcuts: Vec<UserFolderShortcut>,
    pub categories: Vec<(FileCategory, CategoryStats)>,
    pub heavy_files: Vec<FileEntryInfo>,
    pub pdf_files: Vec<FileEntryInfo>,
    pub duplicates: Vec<DuplicateGroup>,
    pub similar_files: Vec<SimilarGroup>,
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes_and_count() {
        assert_eq!(format_bytes(500), "500 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
        assert_eq!(format_count(1234567), "1.234.567");
    }

    #[test]
    fn test_file_category_mapping() {
        assert_eq!(FileCategory::from_extension("PDF"), FileCategory::Pdf);
        assert_eq!(FileCategory::from_extension("docx"), FileCategory::Documents);
        assert_eq!(FileCategory::from_extension("mp4"), FileCategory::Videos);
        assert_eq!(
            FileCategory::from_extension("zip"),
            FileCategory::InstallersAndArchives
        );
    }
}
