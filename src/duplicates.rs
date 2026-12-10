use crate::model::{DuplicateGroup, FileEntryInfo, SimilarGroup};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const PARTIAL_CHUNK: usize = 16 * 1024;
const MAX_DUPLICATE_GROUPS: usize = 250;
const MAX_SIMILAR_GROUPS: usize = 200;

fn partial_hash(path: &Path, size: u64) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; PARTIAL_CHUNK];

    let n = file.read(&mut buf).ok()?;
    hasher.update(&buf[..n]);

    if size > (PARTIAL_CHUNK as u64) * 2 {
        file.seek(SeekFrom::End(-(PARTIAL_CHUNK as i64))).ok()?;
        let n2 = file.read(&mut buf).ok()?;
        hasher.update(&buf[..n2]);
    }
    hasher.update(&size.to_le_bytes());

    Some(*hasher.finalize().as_bytes())
}

fn full_hash(path: &Path) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 128 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(*hasher.finalize().as_bytes())
}

/// Finds exact byte-for-byte duplicate files and similar-name file groups.
pub fn analyze_duplicates_and_similar(
    candidates: &[FileEntryInfo],
) -> (Vec<DuplicateGroup>, Vec<SimilarGroup>) {
    // 1. Group by exact file size
    let mut by_size: HashMap<u64, Vec<&FileEntryInfo>> = HashMap::new();
    for item in candidates {
        by_size.entry(item.size).or_default().push(item);
    }

    let size_groups: Vec<(u64, Vec<&FileEntryInfo>)> = by_size
        .into_iter()
        .filter(|(_, list)| list.len() >= 2)
        .collect();

    // 2. Partial hash in parallel
    let partial_matches: Vec<(u64, [u8; 32], PathBuf)> = size_groups
        .par_iter()
        .flat_map(|(size, list)| {
            let mut local = Vec::new();
            for item in list {
                if let Some(ph) = partial_hash(&item.path, *size) {
                    local.push((*size, ph, item.path.clone()));
                }
            }
            local
        })
        .collect();

    let mut by_partial: HashMap<(u64, [u8; 32]), Vec<PathBuf>> = HashMap::new();
    for (size, ph, path) in partial_matches {
        by_partial.entry((size, ph)).or_default().push(path);
    }

    let partial_groups: Vec<(u64, Vec<PathBuf>)> = by_partial
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .map(|((size, _), paths)| (size, paths))
        .collect();

    // 3. Full BLAKE3 hash in parallel
    let full_matches: Vec<(u64, [u8; 32], PathBuf)> = partial_groups
        .par_iter()
        .flat_map(|(size, paths)| {
            let mut local = Vec::new();
            for p in paths {
                if let Some(fh) = full_hash(p) {
                    local.push((*size, fh, p.clone()));
                }
            }
            local
        })
        .collect();

    let mut by_full: HashMap<(u64, [u8; 32]), Vec<PathBuf>> = HashMap::new();
    for (size, fh, path) in full_matches {
        by_full.entry((size, fh)).or_default().push(path);
    }

    let mut exact_dup_paths: HashSet<PathBuf> = HashSet::new();
    let mut duplicates: Vec<DuplicateGroup> = by_full
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .map(|((size, _), mut paths)| {
            paths.sort();
            for p in &paths {
                exact_dup_paths.insert(p.clone());
            }
            let wasted_bytes = size * (paths.len() as u64 - 1);
            DuplicateGroup {
                file_size: size,
                wasted_bytes,
                paths,
            }
        })
        .collect();

    duplicates.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));
    duplicates.truncate(MAX_DUPLICATE_GROUPS);

    // 4. Similar-name files (e.g. "report.pdf", "report (1).pdf", "report_copy.pdf", "report_v2.pdf")
    let mut by_similar_key: HashMap<(String, String), Vec<FileEntryInfo>> = HashMap::new();
    for item in candidates {
        if item.extension.is_empty() {
            continue;
        }
        let norm = normalize_filename(&item.name);
        if norm.len() < 4 {
            continue;
        }
        by_similar_key
            .entry((norm, item.extension.clone()))
            .or_default()
            .push(item.clone());
    }

    let mut similar_files: Vec<SimilarGroup> = by_similar_key
        .into_iter()
        .filter_map(|((base_name, extension), mut files)| {
            if files.len() < 2 {
                return None;
            }
            // Skip groups where all files are already grouped together as exact duplicates
            let all_exact = files.iter().all(|f| exact_dup_paths.contains(&f.path));
            if all_exact && files.iter().all(|f| f.size == files[0].size) {
                return None;
            }
            files.sort_by(|a, b| b.size.cmp(&a.size));
            let total_bytes: u64 = files.iter().map(|f| f.size).sum();
            Some(SimilarGroup {
                base_name,
                extension,
                total_bytes,
                files,
            })
        })
        .collect();

    similar_files.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    similar_files.truncate(MAX_SIMILAR_GROUPS);

    (duplicates, similar_files)
}

fn normalize_filename(filename: &str) -> String {
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename)
        .to_ascii_lowercase();

    let mut cleaned = stem;
    for suffix in [
        " - copia",
        " - copy",
        "_copia",
        "_copy",
        " copia",
        " copy",
        "_final",
        "-final",
        " final",
    ] {
        if let Some(stripped) = cleaned.strip_suffix(suffix) {
            cleaned = stripped.to_string();
        }
    }

    // Strip trailing " (1)", " (2)", "(1)", "_v1", "_v2", "-1", "-2"
    let trimmed = cleaned.trim_end();
    let without_parens = if trimmed.ends_with(')') {
        if let Some(open) = trimmed.rfind('(') {
            let inside = &trimmed[open + 1..trimmed.len() - 1];
            if !inside.is_empty() && inside.chars().all(|c| c.is_ascii_digit()) {
                trimmed[..open].trim_end()
            } else {
                trimmed
            }
        } else {
            trimmed
        }
    } else {
        trimmed
    };

    let without_version = without_parens
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end_matches(|c: char| c == 'v' || c == 'V')
        .trim_end_matches(|c: char| c == '_' || c == '-' || c == ' ');

    if without_version.len() >= 4 {
        without_version.to_string()
    } else {
        without_parens.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FileCategory;
    use std::io::Write;

    #[test]
    fn test_exact_duplicates_and_similar_names() {
        let temp_dir = std::env::temp_dir().join("espacio_cleaner_test_dups");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let p1 = temp_dir.join("manual.pdf");
        let p2 = temp_dir.join("manual_copia.pdf");
        let p3 = temp_dir.join("manual (1).pdf");

        let payload1 = vec![b'A'; 600 * 1024];
        let mut payload3 = vec![b'A'; 600 * 1024];
        payload3[10] = b'B'; // different content, same base name

        File::create(&p1).unwrap().write_all(&payload1).unwrap();
        File::create(&p2).unwrap().write_all(&payload1).unwrap();
        File::create(&p3).unwrap().write_all(&payload3).unwrap();

        let candidates = vec![
            FileEntryInfo {
                name: "manual.pdf".into(),
                path: p1.clone(),
                size: payload1.len() as u64,
                disk_size: payload1.len() as u64,
                extension: "pdf".into(),
                category: FileCategory::Pdf,
            },
            FileEntryInfo {
                name: "manual_copia.pdf".into(),
                path: p2.clone(),
                size: payload1.len() as u64,
                disk_size: payload1.len() as u64,
                extension: "pdf".into(),
                category: FileCategory::Pdf,
            },
            FileEntryInfo {
                name: "manual (1).pdf".into(),
                path: p3.clone(),
                size: payload3.len() as u64,
                disk_size: payload3.len() as u64,
                extension: "pdf".into(),
                category: FileCategory::Pdf,
            },
        ];

        let (dups, similar) = analyze_duplicates_and_similar(&candidates);
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].paths.len(), 2);
        assert_eq!(dups[0].wasted_bytes, payload1.len() as u64);

        assert_eq!(similar.len(), 1);
        assert_eq!(similar[0].base_name, "manual");
        assert_eq!(similar[0].files.len(), 3);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
