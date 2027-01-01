//! Penulisan berkas secara atomik: `.tmp` di direktori yang sama → `flush` + `sync_all` → `rename`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::ModelError;

/// Menulis `bytes` ke `path` melalui berkas sementara berakhiran `.tmp` di folder yang sama,
/// menyinkronkan data ke disk (`sync_all`), lalu melakukan `rename` atomik.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), ModelError> {
    let parent = path
        .parent()
        .ok_or_else(|| ModelError::InvalidRelativePath {
            value: path.display().to_string(),
            reason: "Path tujuan tidak memiliki direktori induk".to_string(),
        })?;
    fs::create_dir_all(parent).map_err(|e| ModelError::io(parent, e))?;

    let file_name = path.file_name().map_or_else(
        || "output".to_string(),
        |s| s.to_string_lossy().into_owned(),
    );
    // Nama sementara unik per penulisan (PID + nonce) agar dua proses serentak tidak saling
    // menimpa berkas `.tmp` (audit A-P2-11).
    let tmp_path = parent.join(format!(
        ".{file_name}.{}.{}.tmp",
        std::process::id(),
        crate::generate_short_id()
    ));

    let write_result = (|| -> Result<(), ModelError> {
        let mut opts = OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        // Berkas data pengguna (config, instance.lock, salinan DB migrasi) hanya boleh dibaca
        // pemiliknya: `0600` di Unix, ACL warisan folder data di Windows (audit A-P1-01/A-P1-04).
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .open(&tmp_path)
            .map_err(|e| ModelError::io(&tmp_path, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
        }
        file.write_all(bytes)
            .map_err(|e| ModelError::io(&tmp_path, e))?;
        file.flush().map_err(|e| ModelError::io(&tmp_path, e))?;
        file.sync_all().map_err(|e| ModelError::io(&tmp_path, e))?;
        drop(file);
        fs::rename(&tmp_path, path).map_err(|e| ModelError::io(path, e))?;
        Ok(())
    })();

    if write_result.is_err() && tmp_path.exists() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_result
}

/// Menulis string UTF-8 secara atomik ke `path`.
pub fn atomic_write_text(path: &Path, text: &str) -> Result<(), ModelError> {
    atomic_write(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_creates_complete_file_and_no_leftover_tmp() {
        let dir =
            std::env::temp_dir().join(format!("sitasirs-atomic-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let target = dir.join("config.toml");
        atomic_write_text(&target, "tema = 'light'\n").expect("first write");
        atomic_write_text(&target, "tema = 'dark'\n").expect("overwrite via rename");
        assert_eq!(
            fs::read_to_string(&target).expect("read"),
            "tema = 'dark'\n"
        );
        assert!(
            !dir.join("config.toml.tmp").exists(),
            "berkas .tmp tidak boleh tertinggal"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(all(test, unix))]
mod izin_berkas_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn berkas_hasil_atomic_write_hanya_dapat_dibaca_pemilik() {
        let dir =
            std::env::temp_dir().join(format!("sitasirs-atomik-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let target = dir.join("config.toml");
        atomic_write_text(&target, "tema = 'light'\n").expect("tulis");
        let mode = fs::metadata(&target).expect("meta").permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "berkas data pengguna harus 0600, bukan {mode:o}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
