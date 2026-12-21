//! Kontrak mode portabel (`MASTER_PROMPT.md` §3.2) dan validasi relative path.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::ModelError;
use crate::ids::generate_short_id;

/// Asal-usul keputusan root folder data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataDirSource {
    /// Pengguna memberikan `--data-dir <PATH>` secara eksplisit.
    CliFlag,
    /// File `PORTABLE_MODE.txt` ada di samping executable → `<dir_exe>/data/`.
    PortableMarker,
    /// Tidak ada `PORTABLE_MODE.txt` → `%LOCALAPPDATA%\SitasiRS\`.
    LocalAppData,
    /// Fallback ketika `%LOCALAPPDATA%` tidak tersedia → `<dir_exe>/data/`.
    ExeDirFallback,
}

/// Hasil resolusi root data beserta penjelasan sumbernya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataRootDecision {
    pub root: PathBuf,
    pub is_portable: bool,
    pub source: DataDirSource,
}

/// Mengimplementasikan prioritas exact `MASTER_PROMPT.md` §3.2:
/// 1. `--data-dir <PATH>` bila diberikan.
/// 2. `PORTABLE_MODE.txt` di **direktori executable** (bukan CWD!) → `<dir_exe>/data/`.
/// 3. `%LOCALAPPDATA%\SitasiRS\` (atau folder cadangan bila variabel lingkungan tidak ada).
pub fn resolve_data_root(
    cli_data_dir: Option<&Path>,
    exe_path: &Path,
    local_appdata: Option<&Path>,
) -> DataRootDecision {
    if let Some(p) = cli_data_dir.filter(|p| !p.as_os_str().is_empty()) {
        return DataRootDecision {
            root: p.to_path_buf(),
            is_portable: false,
            source: DataDirSource::CliFlag,
        };
    }
    let exe_dir = exe_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if exe_dir.join("PORTABLE_MODE.txt").is_file() {
        return DataRootDecision {
            root: exe_dir.join("data"),
            is_portable: true,
            source: DataDirSource::PortableMarker,
        };
    }
    if let Some(la) = local_appdata.filter(|p| !p.as_os_str().is_empty()) {
        return DataRootDecision {
            root: la.join("SitasiRS"),
            is_portable: false,
            source: DataDirSource::LocalAppData,
        };
    }
    DataRootDecision {
        root: exe_dir.join("data"),
        is_portable: true,
        source: DataDirSource::ExeDirFallback,
    }
}

/// Memvalidasi dan menormalkan path lampiran agar selalu relatif ke root data, tanpa `..` atau drive huruf/absolut.
pub fn normalize_relative_pdf_path(raw: &str) -> Result<String, ModelError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ModelError::InvalidRelativePath {
            value: raw.to_string(),
            reason: "Path kosong".to_string(),
        });
    }
    let slashed = trimmed.replace('\\', "/");
    if slashed.starts_with('/') || slashed.starts_with("//") {
        return Err(ModelError::InvalidRelativePath {
            value: raw.to_string(),
            reason: "Path absolut (diawali '/') tidak diperbolehkan di SQLite".to_string(),
        });
    }
    let bytes = slashed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(ModelError::InvalidRelativePath {
            value: raw.to_string(),
            reason: "Path drive Windows (contoh C:/...) tidak diperbolehkan di SQLite".to_string(),
        });
    }
    let mut clean_segments: Vec<&str> = Vec::new();
    for seg in slashed.split('/') {
        let s = seg.trim();
        if s.is_empty() || s == "." {
            continue;
        }
        if s == ".." {
            return Err(ModelError::InvalidRelativePath {
                value: raw.to_string(),
                reason: "Komponen '..' (naik direktori) dilarang".to_string(),
            });
        }
        clean_segments.push(s);
    }
    if clean_segments.is_empty() {
        return Err(ModelError::InvalidRelativePath {
            value: raw.to_string(),
            reason: "Tidak ada segmen berkas yang tersisa".to_string(),
        });
    }
    // Pastikan PathBuf bersih juga tidak memiliki ParentDir atau RootDir.
    let candidate = PathBuf::from(clean_segments.join("/"));
    for comp in candidate.components() {
        match comp {
            Component::Normal(_) => {}
            _ => {
                return Err(ModelError::InvalidRelativePath {
                    value: raw.to_string(),
                    reason: "Komponen path bukan nama file/folder biasa".to_string(),
                });
            }
        }
    }
    Ok(clean_segments.join("/"))
}

/// Penataan folder dan berkas di dalam `<root_data>/` (`MASTER_PROMPT.md` §3.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLayout {
    pub root: PathBuf,
}

impl DataLayout {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn sqlite_path(&self) -> PathBuf {
        self.root.join("library.sqlite")
    }

    pub fn pdfs_dir(&self) -> PathBuf {
        self.root.join("pdfs")
    }

    pub fn pdfs_year_dir(&self, year: Option<i32>) -> PathBuf {
        match year {
            Some(y) if (1800..=2200).contains(&y) => self.pdfs_dir().join(y.to_string()),
            _ => self.pdfs_dir(),
        }
    }

    pub fn csl_styles_dir(&self) -> PathBuf {
        self.root.join("csl_styles")
    }

    pub fn retraction_watch_dir(&self) -> PathBuf {
        self.root.join("retraction_watch")
    }

    pub fn exports_dir(&self) -> PathBuf {
        self.root.join("exports")
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.root.join("cache")
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("config.toml")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn instance_lock_path(&self) -> PathBuf {
        self.root.join("instance.lock")
    }

    /// Menghitung absolute path pada disk untuk `relative_path` yang tersimpan di SQLite,
    /// setelah melewati validasi tanpa `..` dan tanpa jalur absolut.
    pub fn resolve_stored_relative(&self, relative_path: &str) -> Result<PathBuf, ModelError> {
        let clean = normalize_relative_pdf_path(relative_path)?;
        Ok(self.root.join(clean))
    }

    /// Membuat semua sub-folder standar dan membuktikan folder dapat ditulis.
    /// Mengembalikan `ModelError::ReadOnlyFolder` (bukan `panic!`) bila folder read-only.
    pub fn ensure_initialized(&self) -> Result<(), ModelError> {
        if self.root.exists() && !self.root.is_dir() {
            return Err(ModelError::ReadOnlyFolder {
                path: self.root.clone(),
            });
        }
        fs::create_dir_all(&self.root).map_err(|_| ModelError::ReadOnlyFolder {
            path: self.root.clone(),
        })?;
        let subdirs = [
            self.pdfs_dir(),
            self.csl_styles_dir(),
            self.retraction_watch_dir(),
            self.exports_dir(),
            self.cache_dir(),
            self.logs_dir(),
        ];
        for dir in subdirs {
            fs::create_dir_all(&dir)
                .map_err(|_| ModelError::ReadOnlyFolder { path: dir.clone() })?;
        }
        // Uji tulis nyata (karena ACL Windows atau mount ro dapat lolos `create_dir_all` yang sudah ada).
        let probe = self
            .root
            .join(format!(".sitasirs-writable-{}.tmp", generate_short_id()));
        match fs::write(&probe, b"sitasirs writable probe\n") {
            Ok(()) => {
                let _ = fs::remove_file(&probe);
                Ok(())
            }
            Err(_) => Err(ModelError::ReadOnlyFolder {
                path: self.root.clone(),
            }),
        }
    }
}

/// Mencari folder `Downloads` default milik pengguna dari variabel lingkungan OS
/// (`USERPROFILE\Downloads` di Windows, `$HOME/Downloads` di Linux/Unix) tanpa dependensi eksternal.
pub fn default_downloads_dir() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let p = PathBuf::from(home).join("Downloads");
    if p.is_dir() { Some(p) } else { None }
}

/// Menemukan berkas `.pdf` terbaru berdasarkan waktu modifikasi di dalam `dir` (bukan rekursif).
pub fn find_latest_pdf_in_dir(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let is_pdf = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        if !is_pdf {
            continue;
        }
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        match &best {
            Some((prev, _)) if mtime <= *prev => {}
            _ => best = Some((mtime, p)),
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let p =
            std::env::temp_dir().join(format!("sitasirs-paths-{label}-{}", generate_short_id()));
        fs::create_dir_all(&p).expect("buat temp dir");
        p
    }

    #[test]
    fn priority_order_cli_then_portable_then_localappdata() {
        let base = temp_dir("priority");
        let exe_dir = base.join("bin_folder");
        fs::create_dir_all(&exe_dir).expect("exe dir");
        let exe_path = exe_dir.join("SitasiRS.exe");

        // Tanpa marker dan tanpa --data-dir -> LOCALAPPDATA.
        let d1 = resolve_data_root(None, &exe_path, Some(&base.join("LocalApp")));
        assert_eq!(d1.source, DataDirSource::LocalAppData);
        assert!(!d1.is_portable);
        assert_eq!(d1.root, base.join("LocalApp").join("SitasiRS"));

        // Buat marker PORTABLE_MODE.txt di folder EXE -> <dir_exe>/data/.
        fs::write(exe_dir.join("PORTABLE_MODE.txt"), b"PORTABLE").expect("write marker");
        let d2 = resolve_data_root(None, &exe_path, Some(&base.join("LocalApp")));
        assert_eq!(d2.source, DataDirSource::PortableMarker);
        assert!(d2.is_portable);
        assert_eq!(d2.root, exe_dir.join("data"));

        // --data-dir selalu menang atas marker portabel.
        let custom = base.join("custom-uji");
        let d3 = resolve_data_root(Some(&custom), &exe_path, Some(&base.join("LocalApp")));
        assert_eq!(d3.source, DataDirSource::CliFlag);
        assert_eq!(d3.root, custom);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn relative_pdf_paths_reject_traversal_and_absolute() {
        assert_eq!(
            normalize_relative_pdf_path("pdfs\\2024_Masroni_Manajemen.pdf").expect("valid"),
            "pdfs/2024_Masroni_Manajemen.pdf"
        );
        assert_eq!(
            normalize_relative_pdf_path("pdfs/./a/b.pdf").expect("valid dot"),
            "pdfs/a/b.pdf"
        );
        for bad in [
            "../secret.pdf",
            "pdfs/../../secret.pdf",
            "/etc/passwd",
            "C:\\Users\\Someone\\secret.pdf",
            "C:/Users/Someone/a.pdf",
            "C:relatif-drive.pdf",
            "\\\\server\\share\\a.pdf",
            "",
        ] {
            assert!(
                normalize_relative_pdf_path(bad).is_err(),
                "path '{bad}' seharusnya ditolak!"
            );
        }
        let layout = DataLayout::new(temp_dir("resolve"));
        let ok_path = layout
            .resolve_stored_relative("pdfs/2024_A.pdf")
            .expect("relatif valid dapat di-resolve");
        assert!(ok_path.starts_with(&layout.root));
        assert!(layout.resolve_stored_relative("../../di-luar.pdf").is_err());
        let _ = fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn read_only_or_blocked_root_returns_friendly_error_not_panic() {
        let base = temp_dir("readonly");
        let blocker_file = base.join("bukan_folder");
        fs::write(&blocker_file, b"this is a regular file, not a directory")
            .expect("write blocker");
        let layout = DataLayout::new(&blocker_file);
        let res = layout.ensure_initialized();
        assert!(
            res.is_err(),
            "root yang merupakan file biasa harus gagal ramah"
        );
        let err = res.expect_err("ada error");
        assert!(!err.friendly_user_message().is_empty());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let ro_dir = base.join("read_only_dir");
            fs::create_dir_all(&ro_dir).expect("buat dir read-only uji");
            fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o555)).expect("chmod 555");
            let ro_layout = DataLayout::new(&ro_dir);
            let ro_res = ro_layout.ensure_initialized();
            // Pulihkan izin agar cleanup tidak gagal, lalu periksa hasilnya.
            let _ = fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o755));
            assert!(
                ro_res.is_err(),
                "folder 0o555 harus menghasilkan error ramah"
            );
            assert!(matches!(
                ro_res.err(),
                Some(ModelError::ReadOnlyFolder { .. })
            ));
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn finds_latest_pdf_in_directory_case_insensitively() {
        let d = temp_dir("downloads");
        let older = d.join("lama.pdf");
        let newer = d.join("TERBARU.PDF");
        let txt = d.join("catatan.txt");
        fs::write(&older, b"%PDF-1.4 old").expect("write older");
        std::thread::sleep(std::time::Duration::from_millis(30));
        fs::write(&newer, b"%PDF-1.4 new").expect("write newer");
        fs::write(&txt, b"ignore").expect("write txt");
        assert_eq!(find_latest_pdf_in_dir(&d), Some(newer));
        let _ = fs::remove_dir_all(&d);
    }
}
