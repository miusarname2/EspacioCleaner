use crate::model::{CacheCategory, CacheEntry, FolderStats, RawScanData};
use std::collections::HashSet;
use std::path::PathBuf;

const MIN_CACHE_BYTES: u64 = 1024 * 1024; // 1 MB

fn classify_cache(norm_path: &str) -> Option<(String, CacheCategory)> {
    // Browsers (only safe cache directories, never profile/bookmarks)
    if (norm_path.contains("/google/chrome/") || norm_path.ends_with("/.cache/google-chrome"))
        && (norm_path.ends_with("/cache")
            || norm_path.ends_with("/code cache")
            || norm_path.ends_with("/gpucache")
            || norm_path.ends_with("/cache_data")
            || norm_path.ends_with("/library/caches/google/chrome")
            || norm_path.ends_with("/.cache/google-chrome"))
    {
        return Some(("Caché de Google Chrome".to_string(), CacheCategory::Browser));
    }

    if (norm_path.contains("/microsoft/edge/") || norm_path.ends_with("/.cache/microsoft-edge"))
        && (norm_path.ends_with("/cache")
            || norm_path.ends_with("/code cache")
            || norm_path.ends_with("/gpucache")
            || norm_path.ends_with("/cache_data")
            || norm_path.ends_with("/.cache/microsoft-edge"))
    {
        return Some(("Caché de Microsoft Edge".to_string(), CacheCategory::Browser));
    }

    if (norm_path.contains("/bravesoftware/") || norm_path.ends_with("/.cache/bravesoftware"))
        && (norm_path.ends_with("/cache")
            || norm_path.ends_with("/code cache")
            || norm_path.ends_with("/gpucache")
            || norm_path.ends_with("/.cache/bravesoftware"))
    {
        return Some(("Caché de Brave Browser".to_string(), CacheCategory::Browser));
    }

    if (norm_path.contains("/mozilla/firefox/") && norm_path.ends_with("/cache2"))
        || norm_path.ends_with("/.cache/mozilla/firefox")
        || norm_path.ends_with("/library/caches/firefox")
    {
        return Some(("Caché de Mozilla Firefox".to_string(), CacheCategory::Browser));
    }

    if (norm_path.contains("/opera software/") || norm_path.contains("/vivaldi/"))
        && (norm_path.ends_with("/cache")
            || norm_path.ends_with("/code cache")
            || norm_path.ends_with("/gpucache"))
    {
        return Some(("Caché de Opera / Vivaldi".to_string(), CacheCategory::Browser));
    }

    // Package managers & dev caches
    if norm_path.ends_with("/npm-cache") || norm_path.ends_with("/.npm") {
        return Some(("Caché de npm (Node.js)".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/pnpm-store") || norm_path.ends_with("/.pnpm-store") {
        return Some(("Almacén de pnpm".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/yarn/cache") || norm_path.ends_with("/.cache/yarn") {
        return Some(("Caché de Yarn".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/pip/cache") || norm_path.ends_with("/.cache/pip") || norm_path.ends_with("/library/caches/pip") {
        return Some(("Caché de pip (Python)".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/uv/cache") || norm_path.ends_with("/.cache/uv") {
        return Some(("Caché de uv (Python)".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.cargo/registry/cache") || norm_path.ends_with("/.cargo/registry/src") {
        return Some(("Caché de Cargo (Rust)".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.gradle/caches") {
        return Some(("Caché de Gradle".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.m2/repository") {
        return Some(("Repositorio caché de Maven".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.nuget/packages") {
        return Some(("Paquetes en caché de NuGet".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/go/pkg/mod/cache") || norm_path.ends_with("/.cache/go-build") {
        return Some(("Caché de compilación Go".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/ms-playwright") || norm_path.ends_with("/.cache/puppeteer") {
        return Some(("Navegadores de Playwright / Puppeteer".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.cache/huggingface") || norm_path.ends_with("/.cache/torch") {
        return Some(("Caché de modelos IA (HuggingFace / PyTorch)".to_string(), CacheCategory::PackageManager));
    }

    // System & user Temp / Shader / Logs
    if norm_path.ends_with("/appdata/local/temp") {
        return Some(("Temporales de usuario (Temp)".to_string(), CacheCategory::Temporary));
    }
    if norm_path.ends_with("/windows/temp") {
        return Some(("Temporales del sistema (Windows\\Temp)".to_string(), CacheCategory::Temporary));
    }
    if norm_path.ends_with("/appdata/local/crashdumps") {
        return Some(("Volcados de errores (CrashDumps)".to_string(), CacheCategory::Temporary));
    }
    if norm_path.ends_with("/appdata/local/d3dscache")
        || norm_path.ends_with("/nvidia/dxcache")
        || norm_path.ends_with("/nvidia/glcache")
        || norm_path.ends_with("/amd/dxcache")
    {
        return Some(("Caché de Shaders GPU (DirectX / NVIDIA / AMD)".to_string(), CacheCategory::Temporary));
    }
    if norm_path.ends_with("/library/developer/xcode/deriveddata") {
        return Some(("Xcode DerivedData".to_string(), CacheCategory::PackageManager));
    }
    if norm_path.ends_with("/.cache/thumbnails") {
        return Some(("Miniaturas en caché (Thumbnails)".to_string(), CacheCategory::Temporary));
    }
    if norm_path == "/var/tmp" || norm_path.ends_with("/library/logs") {
        return Some(("Registros y temporales del sistema".to_string(), CacheCategory::Temporary));
    }

    None
}

pub fn detect_known_caches(raw: &RawScanData) -> Vec<CacheEntry> {
    let mut candidates: Vec<(String, CacheCategory, PathBuf, &FolderStats)> = Vec::new();

    for (path, stats) in &raw.folder_stats {
        if stats.bytes < MIN_CACHE_BYTES && stats.disk_bytes < MIN_CACHE_BYTES {
            continue;
        }
        let norm = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        if let Some((name, cat)) = classify_cache(&norm) {
            candidates.push((name, cat, path.clone(), stats));
        }
    }

    // Sort largest first, then filter overlapping parent/child cache paths
    candidates.sort_by(|a, b| b.3.bytes.cmp(&a.3.bytes));

    let mut claimed: HashSet<String> = HashSet::new();
    let mut out = Vec::new();

    for (name, category, path, stats) in candidates {
        let norm = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        let prefix = format!("{}/", norm.trim_end_matches('/'));
        let overlaps = claimed.iter().any(|c| {
            let c_prefix = format!("{}/", c.trim_end_matches('/'));
            norm == *c || norm.starts_with(&c_prefix) || c.starts_with(&prefix)
        });
        if overlaps {
            continue;
        }
        claimed.insert(norm);
        out.push(CacheEntry {
            name,
            category,
            path,
            bytes: stats.bytes,
            disk_bytes: stats.disk_bytes,
            file_count: stats.file_count,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FileCategory;
    use std::collections::HashMap;

    #[test]
    fn test_detect_known_caches() {
        let mut folder_stats = HashMap::new();
        folder_stats.insert(
            PathBuf::from(r"C:\Users\Test\AppData\Local\npm-cache"),
            FolderStats {
                bytes: 500 * 1024 * 1024,
                disk_bytes: 510 * 1024 * 1024,
                file_count: 1200,
            },
        );
        folder_stats.insert(
            PathBuf::from(r"C:\Users\Test\AppData\Local\Temp"),
            FolderStats {
                bytes: 200 * 1024 * 1024,
                disk_bytes: 204 * 1024 * 1024,
                file_count: 350,
            },
        );
        folder_stats.insert(
            PathBuf::from(r"C:\Users\Test\AppData\Local\Google\Chrome\User Data\Default\Cache"),
            FolderStats {
                bytes: 150 * 1024 * 1024,
                disk_bytes: 152 * 1024 * 1024,
                file_count: 800,
            },
        );

        let raw = RawScanData {
            root: PathBuf::from(r"C:\"),
            total_bytes: 0,
            total_disk_bytes: 0,
            total_files: 0,
            total_dirs: 0,
            skipped_dirs: 0,
            duration_secs: 1.0,
            folder_stats,
            categories: HashMap::<FileCategory, _>::new(),
            heavy_files: vec![],
            pdf_files: vec![],
            dup_candidates: vec![],
        };

        let caches = detect_known_caches(&raw);
        assert_eq!(caches.len(), 3);
        assert_eq!(caches[0].category, CacheCategory::PackageManager);
        assert_eq!(caches[1].category, CacheCategory::Temporary);
        assert_eq!(caches[2].category, CacheCategory::Browser);
    }
}
