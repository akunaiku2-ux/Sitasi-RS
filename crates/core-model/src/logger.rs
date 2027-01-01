//! Logger diagnostik berkas lokal berotasi otomatis (`MASTER_PROMPT.md` §3).
//!
//! Karena rilis Windows memakai `#![windows_subsystem = "windows"]` (tanpa jendela konsol),
//! peringatan startup, kegagalan basis data, dan galat thread worker dicatat aman ke
//! `<data_root>/logs/sitasirs.log` dengan rotasi ukuran maksimum (1 MB × 3 berkas)
//! serta penyamaran otomatis nilai token/kunci API.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::paths::DataLayout;
use crate::time::now_iso8601;

/// Ukuran maksimum berkas log aktif sebelum dirotasi (1 MiB).
pub const MAX_LOG_FILE_BYTES: u64 = 1024 * 1024;
/// Jumlah arsip log rotasi yang dipertahankan (`sitasirs.log.1`, `sitasirs.log.2`).
const MAX_ROTATED_BACKUPS: usize = 2;

static LOG_LOCK: Mutex<()> = Mutex::new(());

/// Path berkas log aktif di dalam folder data (`<data_root>/logs/sitasirs.log`).
pub fn log_file_path(data_root: &Path) -> PathBuf {
    DataLayout::new(data_root).logs_dir().join("sitasirs.log")
}

/// Menambahkan satu baris log berstempel waktu UTC ke `<data_root>/logs/sitasirs.log`.
/// Aman dipanggil dari banyak thread; tidak pernah `panic!` bila disk penuh / *read-only*.
pub fn append_log(data_root: &Path, level: &str, component: &str, message: &str) {
    append_log_with_limit(data_root, level, component, message, MAX_LOG_FILE_BYTES);
}

/// Varian internal/uji dengan batas byte rotasi yang dapat disesuaikan.
pub fn append_log_with_limit(
    data_root: &Path,
    level: &str,
    component: &str,
    message: &str,
    max_bytes: u64,
) {
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let logs_dir = DataLayout::new(data_root).logs_dir();
    if fs::create_dir_all(&logs_dir).is_err() {
        return;
    }
    let path = logs_dir.join("sitasirs.log");
    rotate_if_needed(&path, max_bytes.max(128));

    let clean_msg = redact_secrets(message);
    let single_line = clean_msg.replace(['\r', '\n'], " ");
    let line = format!(
        "{} [{}] [{}] {}\n",
        now_iso8601(),
        level.trim().to_ascii_uppercase(),
        component.trim(),
        single_line.trim()
    );
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = file.write_all(line.as_bytes());
    }
}

fn rotate_if_needed(path: &Path, max_bytes: u64) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() < max_bytes {
        return;
    }
    for idx in (1..=MAX_ROTATED_BACKUPS).rev() {
        let dst = rotated_path(path, idx);
        if idx == MAX_ROTATED_BACKUPS {
            let _ = fs::remove_file(&dst);
        } else {
            let src = rotated_path(path, idx);
            let next = rotated_path(path, idx + 1);
            if src.exists() {
                let _ = fs::rename(&src, &next);
            }
        }
        if idx == 1 && path.exists() {
            let _ = fs::rename(path, &dst);
        }
    }
}

fn rotated_path(active: &Path, index: usize) -> PathBuf {
    PathBuf::from(format!("{}.{}", active.display(), index))
}

/// Daftar **kunci** kredensial yang nilainya tidak boleh pernah muncul di log (audit A-P1-04).
///
/// Redaksi berbasis daftar kunci (bukan pola nilai) sehingga kunci baru seperti `password`,
/// `access_token`, atau `email` pada berkas konfigurasi ikut tersamarkan walau format nilainya
/// tidak dikenali (JSON, query string, maupun `key: value`).
const SENSITIVE_KEYS: [&str; 13] = [
    "api_key",
    "apikey",
    "api-key",
    "x-api-key",
    "access_token",
    "token",
    "password",
    "passwd",
    "secret",
    "authorization",
    "email",
    "mailto",
    "private_key",
];

/// Menyamarkan nilai kredensial sebelum ditulis ke log.
///
/// Menangani `Bearer <token>`, `key=value`, `key: value`, dan bentuk JSON `"key":"value"`.
pub fn redact_secrets(input: &str) -> String {
    let mut out = input.to_string();
    out = redact_after_token(&out, "Bearer ");
    for key in SENSITIVE_KEYS {
        for (prefix, suffix) in [("", "="), ("", ": "), ("", ":"), ("\"", "\":")] {
            let needle = format!("{prefix}{key}{suffix}");
            out = redact_after_token(&out, &needle);
        }
    }
    out
}

fn redact_after_token(s: &str, needle: &str) -> String {
    let low_needle = needle.to_ascii_lowercase();
    let mut result = String::with_capacity(s.len());
    let mut cursor = 0_usize;
    while cursor < s.len() {
        let Some(rest) = s.get(cursor..) else {
            break;
        };
        let rest_low = rest.to_ascii_lowercase();
        let Some(found) = rest_low.find(&low_needle) else {
            result.push_str(rest);
            break;
        };
        let end_tok = cursor + found + needle.len();
        if let Some(prefix) = s.get(cursor..end_tok) {
            result.push_str(prefix);
        }
        result.push_str("[REDACTED]");
        let mut skip = end_tok;
        // Lewati spasi dan tanda kutip pembuka agar nilai berbentuk JSON (`"api_key":"abc"`) ikut tersamar.
        let mut leading = true;
        for ch in s[end_tok..].chars() {
            if leading && matches!(ch, ' ' | '\t' | '"' | '\'') {
                skip += ch.len_utf8();
                continue;
            }
            leading = false;
            if ch.is_whitespace() || matches!(ch, '&' | ';' | ',' | '"' | '\'' | ')') {
                break;
            }
            skip += ch.len_utf8();
        }
        cursor = skip;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate_short_id;

    #[test]
    fn redacts_common_api_tokens() {
        let raw = "GET failed with Bearer secret123 and api_key=abc999&per-page=5; x-api-key: xyz";
        let clean = redact_secrets(raw);
        assert!(!clean.contains("secret123"));
        assert!(!clean.contains("abc999"));
        assert!(!clean.contains("xyz"));
        assert!(clean.contains("per-page=5"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn redaksi_berbasis_kunci_menutup_bentuk_json_dan_kunci_lain() {
        let raw = concat!(
            "{\"api_key\":\"json-secret\",\"email\":\"a@b.test\"} ",
            "PASSWORD: hunter2 ",
            "Authorization: Bearer tok-lain ",
            "mailto:admin@situs.test ",
            "count=7"
        );
        let clean = redact_secrets(raw);
        for bocor in [
            "json-secret",
            "a@b.test",
            "hunter2",
            "tok-lain",
            "admin@situs.test",
        ] {
            assert!(
                !clean.contains(bocor),
                "nilai rahasia {bocor} bocor di: {clean}"
            );
        }
        assert!(
            clean.contains("count=7"),
            "nilai non-rahasia harus utuh: {clean}"
        );
    }

    #[test]
    fn rotates_log_file_when_threshold_exceeded() {
        let dir = std::env::temp_dir().join(format!("sitasirs-log-test-{}", generate_short_id()));
        let msg = "pesan uji rotasi log yang cukup panjang untuk memicu perpindahan arsip";
        for _ in 0..8 {
            append_log_with_limit(&dir, "info", "test", msg, 180);
        }
        let active = log_file_path(&dir);
        assert!(active.is_file());
        assert!(rotated_path(&active, 1).is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}
