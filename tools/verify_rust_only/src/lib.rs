//! Pemeriksa integritas repositori SitasiRS.
//!
//! Memastikan bahwa:
//! 1. Tidak ada berkas kode non-Rust di `crates/` maupun `tools/`.
//! 2. Tidak ada folder warisan template non-Rust (`app/`, `gradle/`, `public/`) di root proyek.
//! 3. Tidak ada file biner hasil build (`.exe`, `.dll`, `.zip`, `.msi`) yang ikut disimpan di luar `target/`.

#![deny(clippy::all)]

use std::fs;
use std::path::{Path, PathBuf};

/// Ekstensi berkas kode non-Rust yang dilarang di dalam `crates/` dan `tools/`.
pub const FORBIDDEN_CODE_EXTENSIONS: &[&str] = &[
    "js", "jsx", "mjs", "cjs", "ts", "tsx", "html", "htm", "css", "py", "pyw", "vba", "dotm", "cs",
    "java", "kt", "kts", "c", "cc", "cpp", "cxx", "h", "hpp",
];

/// Nama direktori root yang dilarang (sisa template aplikasi non-Rust).
pub const FORBIDDEN_ROOT_DIRS: &[&str] = &["app", "gradle", "public"];

/// Ekstensi artefak hasil build yang tidak boleh berada di pohon sumber repositori.
pub const FORBIDDEN_BUILD_ARTIFACT_EXTENSIONS: &[&str] = &["exe", "dll", "zip", "msi"];

/// Ringkasan hasil pemindaian repositori.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReport {
    /// Jumlah berkas yang berhasil diperiksa di `crates/` dan `tools/`.
    pub scanned_files: usize,
    /// Daftar pelanggaran yang ditemukan (kosong bila repositori bersih).
    pub violations: Vec<String>,
}

impl ScanReport {
    /// Mengembalikan `true` bila tidak ditemukan pelanggaran apa pun.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.violations.is_empty()
    }
}

fn lowercase_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
}

fn is_inside_target_or_git(root: &Path, dir: &Path) -> bool {
    dir.strip_prefix(root).is_ok_and(|rel| {
        rel.components().next().is_some_and(|comp| {
            let name = comp.as_os_str().to_string_lossy();
            name == "target" || name == ".git"
        })
    })
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            errors.push(format!("Gagal membaca direktori {}: {err}", dir.display()));
            return;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                match entry.file_type() {
                    Ok(ft) if ft.is_dir() => {
                        if !ft.is_symlink() {
                            collect_files_recursive(&path, out, errors);
                        }
                    }
                    Ok(_) => out.push(path),
                    Err(err) => {
                        errors.push(format!("Gagal membaca metadata {}: {err}", path.display()));
                    }
                }
            }
            Err(err) => errors.push(format!("Entri direktori tidak dapat dibaca: {err}")),
        }
    }
}

/// Memeriksa repositori pada `root` dan mengembalikan laporan lengkap tanpa melakukan `panic!`.
pub fn scan_repository(root: &Path) -> ScanReport {
    let mut violations = Vec::new();
    let mut scanned_files = 0_usize;

    for dir_name in FORBIDDEN_ROOT_DIRS {
        let candidate = root.join(dir_name);
        if candidate.is_dir() {
            violations.push(format!(
                "Direktori terlarang `{dir_name}/` ditemukan di root repositori ({}) — hapus sisa template non-Rust.",
                candidate.display()
            ));
        }
    }

    for code_dir in ["crates", "tools"] {
        let dir = root.join(code_dir);
        if !dir.exists() {
            continue;
        }
        if !dir.is_dir() {
            violations.push(format!(
                "{code_dir} ada tetapi bukan direktori: {}",
                dir.display()
            ));
            continue;
        }
        let mut files = Vec::new();
        let mut io_errors = Vec::new();
        collect_files_recursive(&dir, &mut files, &mut io_errors);
        violations.extend(io_errors);
        files.sort();
        for file in files {
            scanned_files += 1;
            if let Some(ext) = lowercase_extension(&file)
                && FORBIDDEN_CODE_EXTENSIONS.contains(&ext.as_str())
            {
                violations.push(format!(
                    "Berkas kode non-Rust terlarang di {code_dir}: {} (ekstensi .{ext})",
                    file.display()
                ));
            }
        }
    }

    // Periksa seluruh pohon (kecuali .git dan target) terhadap biner build hasil kompilasi.
    let mut all_files = Vec::new();
    let mut all_io_errors = Vec::new();
    collect_repo_files(root, root, &mut all_files, &mut all_io_errors);
    violations.extend(all_io_errors);
    all_files.sort();
    for file in all_files {
        if let Some(ext) = lowercase_extension(&file)
            && FORBIDDEN_BUILD_ARTIFACT_EXTENSIONS.contains(&ext.as_str())
        {
            violations.push(format!(
                "Artefak biner hasil build dilarang di pohon repo (gunakan Actions Artifacts/Releases): {} (ekstensi .{ext})",
                file.display()
            ));
        }
    }

    ScanReport {
        scanned_files,
        violations,
    }
}

fn collect_repo_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
    if is_inside_target_or_git(root, dir) {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            errors.push(format!(
                "Tidak dapat memindai direktori {}: {err}",
                dir.display()
            ));
            return;
        }
    };
    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                match entry.file_type() {
                    Ok(ft) if ft.is_dir() => {
                        if !ft.is_symlink() {
                            collect_repo_files(root, &path, out, errors);
                        }
                    }
                    Ok(_) => out.push(path),
                    Err(err) => errors.push(format!("Gagal stat {}: {err}", path.display())),
                }
            }
            Err(err) => errors.push(format!("Entri direktori bermasalah: {err}")),
        }
    }
}

/// Format ringkasan menjadi teks CLI yang informatif.
pub fn format_report(root: &Path, report: &ScanReport) -> String {
    if report.is_clean() {
        format!(
            "verify_rust_only: BERSIH — {} berkas di crates/ dan tools/ diperiksa di {}; tidak ada kode non-Rust, direktori template terlarang, atau artefak biner build.",
            report.scanned_files,
            root.display()
        )
    } else {
        let mut msg = format!(
            "verify_rust_only: GAGAL — ditemukan {} pelanggaran:\n",
            report.violations.len()
        );
        for v in &report.violations {
            msg.push_str(&format!("  - {v}\n"));
        }
        msg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestWorkspace {
        path: PathBuf,
    }

    impl TestWorkspace {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sitasirs-verify-test-{label}-{}-{n}",
                std::process::id()
            ));
            if path.exists() {
                let _ = fs::remove_dir_all(&path);
            }
            fs::create_dir_all(&path).expect("test temp dir dapat dibuat");
            Self { path }
        }

        fn write(&self, relative: &str) {
            let full = self.path.join(relative);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("buat parent test dir");
            }
            fs::write(&full, b"test content\n").expect("tulis berkas test");
        }
    }

    impl Drop for TestWorkspace {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn clean_rust_repository_passes() {
        let ws = TestWorkspace::new("clean");
        ws.write("crates/core-model/src/lib.rs");
        ws.write("crates/id-norm/src/main.rs");
        ws.write("tools/verify_rust_only/src/main.rs");
        ws.write("docs/MASTER_PROMPT.md");
        ws.write("Cargo.toml");
        // Dokumen fixture di tests/fixtures bukan kode aplikasi dan bukan biner build.
        ws.write("tests/fixtures/mendeley_sample.docx");
        ws.write("tests/fixtures/sample.bib");
        let report = scan_repository(&ws.path);
        assert!(report.is_clean(), "harus bersih: {:?}", report.violations);
        assert_eq!(report.scanned_files, 3);
    }

    #[test]
    fn every_forbidden_code_extension_is_caught() {
        for ext in FORBIDDEN_CODE_EXTENSIONS {
            let ws = TestWorkspace::new("ext");
            ws.write(&format!("crates/sample/src/bad_file.{ext}"));
            let report = scan_repository(&ws.path);
            assert!(
                !report.is_clean(),
                "ekstensi .{ext} seharusnya gagal di CI!"
            );
        }
    }

    #[test]
    fn uppercase_extensions_in_tools_and_crates_are_caught() {
        let ws = TestWorkspace::new("case");
        ws.write("crates/ui/app.Js");
        ws.write("tools/helper/RUN.PY");
        ws.write("crates/a/build.HTML");
        let report = scan_repository(&ws.path);
        assert_eq!(report.violations.len(), 3, "{:?}", report.violations);
    }

    #[test]
    fn forbidden_template_dirs_fail_scan() {
        for dir_name in FORBIDDEN_ROOT_DIRS {
            let ws = TestWorkspace::new("legacy");
            ws.write(&format!("{dir_name}/README.txt"));
            let report = scan_repository(&ws.path);
            assert!(!report.is_clean(), "folder {dir_name}/ harus ditolak");
        }
    }

    #[test]
    fn compiled_binaries_are_forbidden_even_outside_crates() {
        let ws = TestWorkspace::new("bin");
        ws.write("dist/SitasiRS.exe");
        ws.write("dist/pdfium.dll");
        ws.write("dist/package.zip");
        ws.write("dist/setup.msi");
        // Target/ adalah hasil build CI lokal yang di-gitignore, jadi tidak ikut membatalkan scan pohon kerja CI.
        ws.write("target/release/SitasiRS.exe");
        let report = scan_repository(&ws.path);
        assert_eq!(report.violations.len(), 4, "{:?}", report.violations);
    }

    #[test]
    fn non_rust_code_outside_crates_and_tools_is_not_flagged_but_text_only() {
        let ws = TestWorkspace::new("outside");
        // File dokumentasi atau konfigurasi workflow di luar crates/ dan tools/ tidak dipindai sebagai kode aplikasi,
        // tetapi folder root `app/` tetap dilarang karena termasuk daftar root terlarang.
        ws.write("scripts-helper-notes.txt");
        let report = scan_repository(&ws.path);
        assert!(report.is_clean());
    }

    #[test]
    fn real_repository_root_passes_self_scan() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("manifest tools/verify_rust_only berada dua tingkat di bawah root");
        let report = scan_repository(root);
        assert!(
            report.is_clean(),
            "repositori asli harus bersih: {:?}",
            report.violations
        );
    }
}
