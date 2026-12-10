use crate::model::{CacheCategory, ScanResult, format_bytes};
use std::fmt::Write as _;
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        for ch in s.chars() {
            if ch == '"' {
                out.push_str("\"\"");
            } else {
                out.push(ch);
            }
        }
        out.push('"');
        out
    } else {
        s.to_string()
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn cache_cat_str(cat: CacheCategory) -> &'static str {
    match cat {
        CacheCategory::Browser => "BrowserCache",
        CacheCategory::PackageManager => "PackageManagerCache",
        CacheCategory::Temporary => "TemporaryFiles",
    }
}

pub fn render_csv(res: &ScanResult) -> String {
    let mut out = String::new();
    // UTF-8 BOM for clean Excel opening with Spanish/CJK/Cyrillic characters
    out.push('\u{FEFF}');
    out.push_str("Seccion,Nombre,Detalle,Tamano_Logico_Bytes,Tamano_En_Disco_Bytes,Tamano_Logico,Tamano_En_Disco,Cantidad,Ruta\r\n");

    let _ = writeln!(
        out,
        "Resumen,{},{},{},{},{},{},{},{}",
        csv_escape("Escaneo completo"),
        csv_escape(&format!("{:.1}s", res.duration_secs)),
        res.total_bytes,
        res.total_disk_bytes,
        csv_escape(&format_bytes(res.total_bytes)),
        csv_escape(&format_bytes(res.total_disk_bytes)),
        res.total_files,
        csv_escape(&res.root.to_string_lossy()),
    );

    for app in &res.apps {
        let primary_path = app
            .folders
            .first()
            .map(|f| f.path.to_string_lossy().to_string())
            .unwrap_or_default();
        let detail = if app.publisher.is_empty() {
            app.version.clone()
        } else if app.version.is_empty() {
            app.publisher.clone()
        } else {
            format!("{} v{}", app.publisher, app.version)
        };
        let _ = writeln!(
            out,
            "Programa,{},{},{},{},{},{},{},{}",
            csv_escape(&app.name),
            csv_escape(&detail),
            app.total_bytes,
            app.total_disk_bytes,
            csv_escape(&format_bytes(app.total_bytes)),
            csv_escape(&format_bytes(app.total_disk_bytes)),
            app.folders.len(),
            csv_escape(&primary_path),
        );
    }

    for cache in &res.caches {
        let _ = writeln!(
            out,
            "Cache,{},{},{},{},{},{},{},{}",
            csv_escape(&cache.name),
            csv_escape(cache_cat_str(cache.category)),
            cache.bytes,
            cache.disk_bytes,
            csv_escape(&format_bytes(cache.bytes)),
            csv_escape(&format_bytes(cache.disk_bytes)),
            cache.file_count,
            csv_escape(&cache.path.to_string_lossy()),
        );
    }

    for (cat, stats) in &res.categories {
        let _ = writeln!(
            out,
            "Categoria,{},,{},{},{},{},{},",
            csv_escape(cat.label()),
            stats.bytes,
            stats.disk_bytes,
            csv_escape(&format_bytes(stats.bytes)),
            csv_escape(&format_bytes(stats.disk_bytes)),
            stats.count,
        );
    }

    for pdf in &res.pdf_files {
        let _ = writeln!(
            out,
            "PDF,{},,{},{},{},{},1,{}",
            csv_escape(&pdf.name),
            pdf.size,
            pdf.disk_size,
            csv_escape(&format_bytes(pdf.size)),
            csv_escape(&format_bytes(pdf.disk_size)),
            csv_escape(&pdf.path.to_string_lossy()),
        );
    }

    for heavy in &res.heavy_files {
        let _ = writeln!(
            out,
            "ArchivoPesado,{},{},{},{},{},{},1,{}",
            csv_escape(&heavy.name),
            csv_escape(&heavy.extension),
            heavy.size,
            heavy.disk_size,
            csv_escape(&format_bytes(heavy.size)),
            csv_escape(&format_bytes(heavy.disk_size)),
            csv_escape(&heavy.path.to_string_lossy()),
        );
    }

    for (idx, grp) in res.duplicates.iter().enumerate() {
        for p in &grp.paths {
            let _ = writeln!(
                out,
                "DuplicadoExacto,Grupo {},Copias: {} (desperdicio {}),{},{},{},{},1,{}",
                idx + 1,
                grp.paths.len(),
                format_bytes(grp.wasted_bytes),
                grp.file_size,
                grp.file_size,
                csv_escape(&format_bytes(grp.file_size)),
                csv_escape(&format_bytes(grp.file_size)),
                csv_escape(&p.to_string_lossy()),
            );
        }
    }

    out
}

pub fn render_json(res: &ScanResult) -> String {
    let mut out = String::with_capacity(16 * 1024);
    out.push_str("{\n");
    let _ = writeln!(out, "  \"summary\": {{");
    let _ = writeln!(
        out,
        "    \"root\": {},",
        json_escape(&res.root.to_string_lossy())
    );
    let _ = writeln!(out, "    \"total_logical_bytes\": {},", res.total_bytes);
    let _ = writeln!(out, "    \"total_disk_bytes\": {},", res.total_disk_bytes);
    let _ = writeln!(out, "    \"total_files\": {},", res.total_files);
    let _ = writeln!(out, "    \"total_dirs\": {},", res.total_dirs);
    let _ = writeln!(out, "    \"skipped_dirs\": {},", res.skipped_dirs);
    let _ = writeln!(out, "    \"duration_secs\": {:.2}", res.duration_secs);
    out.push_str("  },\n");

    // Apps
    out.push_str("  \"programs\": [\n");
    for (i, app) in res.apps.iter().enumerate() {
        out.push_str("    {\n");
        let _ = writeln!(out, "      \"name\": {},", json_escape(&app.name));
        let _ = writeln!(out, "      \"publisher\": {},", json_escape(&app.publisher));
        let _ = writeln!(out, "      \"version\": {},", json_escape(&app.version));
        let _ = writeln!(out, "      \"logical_bytes\": {},", app.total_bytes);
        let _ = writeln!(out, "      \"disk_bytes\": {},", app.total_disk_bytes);
        out.push_str("      \"folders\": [");
        for (j, f) in app.folders.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "\n        {{\"label\": {}, \"path\": {}, \"logical_bytes\": {}, \"disk_bytes\": {}, \"file_count\": {}}}",
                json_escape(&f.label),
                json_escape(&f.path.to_string_lossy()),
                f.bytes,
                f.disk_bytes,
                f.file_count
            );
        }
        if !app.folders.is_empty() {
            out.push_str("\n      ");
        }
        out.push_str("]\n");
        out.push_str(if i + 1 < res.apps.len() { "    },\n" } else { "    }\n" });
    }
    out.push_str("  ],\n");

    // Caches
    out.push_str("  \"caches\": [\n");
    for (i, c) in res.caches.iter().enumerate() {
        let _ = write!(
            out,
            "    {{\"name\": {}, \"category\": {}, \"path\": {}, \"logical_bytes\": {}, \"disk_bytes\": {}, \"file_count\": {}}}",
            json_escape(&c.name),
            json_escape(cache_cat_str(c.category)),
            json_escape(&c.path.to_string_lossy()),
            c.bytes,
            c.disk_bytes,
            c.file_count
        );
        out.push_str(if i + 1 < res.caches.len() { ",\n" } else { "\n" });
    }
    out.push_str("  ],\n");

    // Categories
    out.push_str("  \"categories\": [\n");
    for (i, (cat, st)) in res.categories.iter().enumerate() {
        let _ = write!(
            out,
            "    {{\"category\": {}, \"logical_bytes\": {}, \"disk_bytes\": {}, \"count\": {}}}",
            json_escape(cat.label()),
            st.bytes,
            st.disk_bytes,
            st.count
        );
        out.push_str(if i + 1 < res.categories.len() { ",\n" } else { "\n" });
    }
    out.push_str("  ],\n");

    // PDFs
    out.push_str("  \"pdf_files\": [\n");
    for (i, f) in res.pdf_files.iter().enumerate() {
        let _ = write!(
            out,
            "    {{\"name\": {}, \"path\": {}, \"logical_bytes\": {}, \"disk_bytes\": {}}}",
            json_escape(&f.name),
            json_escape(&f.path.to_string_lossy()),
            f.size,
            f.disk_size
        );
        out.push_str(if i + 1 < res.pdf_files.len() { ",\n" } else { "\n" });
    }
    out.push_str("  ],\n");

    // Heavy files
    out.push_str("  \"heavy_files\": [\n");
    for (i, f) in res.heavy_files.iter().enumerate() {
        let _ = write!(
            out,
            "    {{\"name\": {}, \"path\": {}, \"logical_bytes\": {}, \"disk_bytes\": {}, \"extension\": {}}}",
            json_escape(&f.name),
            json_escape(&f.path.to_string_lossy()),
            f.size,
            f.disk_size,
            json_escape(&f.extension)
        );
        out.push_str(if i + 1 < res.heavy_files.len() { ",\n" } else { "\n" });
    }
    out.push_str("  ],\n");

    // Exact duplicates
    out.push_str("  \"exact_duplicates\": [\n");
    for (i, grp) in res.duplicates.iter().enumerate() {
        out.push_str("    {\n");
        let _ = writeln!(out, "      \"file_size\": {},", grp.file_size);
        let _ = writeln!(out, "      \"wasted_bytes\": {},", grp.wasted_bytes);
        out.push_str("      \"paths\": [");
        for (j, p) in grp.paths.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            out.push_str(&json_escape(&p.to_string_lossy()));
        }
        out.push_str("]\n");
        out.push_str(if i + 1 < res.duplicates.len() { "    },\n" } else { "    }\n" });
    }
    out.push_str("  ]\n");
    out.push_str("}\n");

    out
}

pub fn write_csv_report(res: &ScanResult, path: &Path) -> std::io::Result<()> {
    let content = render_csv(res);
    let mut file = File::create(path)?;
    file.write_all(content.as_bytes())
}

pub fn write_json_report(res: &ScanResult, path: &Path) -> std::io::Result<()> {
    let content = render_json(res);
    let mut file = File::create(path)?;
    file.write_all(content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AppEntry, AppFolder, CacheEntry, FolderStats};
    use std::collections::HashMap;
    use std::path::PathBuf;

    #[test]
    fn test_export_csv_and_json() {
        let res = ScanResult {
            root: PathBuf::from(r"C:\Test"),
            total_bytes: 1024,
            total_disk_bytes: 4096,
            total_files: 1,
            total_dirs: 1,
            skipped_dirs: 0,
            duration_secs: 0.5,
            apps: vec![AppEntry {
                id: 1,
                name: "Test \"App\"".into(),
                publisher: "Pub, Inc.".into(),
                version: "1.0".into(),
                total_bytes: 1024,
                total_disk_bytes: 4096,
                folders: vec![AppFolder {
                    label: "Install".into(),
                    path: PathBuf::from(r"C:\Test\App"),
                    bytes: 1024,
                    disk_bytes: 4096,
                    file_count: 1,
                }],
                icon: None,
                from_registry: true,
            }],
            caches: vec![CacheEntry {
                name: "npm".into(),
                category: CacheCategory::PackageManager,
                path: PathBuf::from(r"C:\Test\.npm"),
                bytes: 512,
                disk_bytes: 4096,
                file_count: 2,
            }],
            folder_stats: HashMap::<PathBuf, FolderStats>::new(),
            user_shortcuts: vec![],
            categories: vec![],
            heavy_files: vec![],
            pdf_files: vec![],
            duplicates: vec![],
            similar_files: vec![],
        };

        let csv = render_csv(&res);
        assert!(csv.starts_with('\u{FEFF}'));
        assert!(csv.contains("\"Test \"\"App\"\"\""));
        assert!(csv.contains("4096"));

        let json = render_json(&res);
        assert!(json.contains("\"total_disk_bytes\": 4096"));
        assert!(json.contains("Test \\\"App\\\""));
        assert!(json.contains("\"caches\": ["));
    }
}
