//! Pembaca CSV RFC 4180 (murni `std` — tahan kutip berisi koma, kutip ganda `""`, dan baris baru di dalam sel)
//! untuk snapshot **Retraction Watch** lokal milik pengguna (`retraction_watch/*.csv`).

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use sitasirs_core_model::{Reference, RetractionStatus};
use sitasirs_id_norm::normalize_doi;

use crate::AuditError;

/// Mem-parse teks CSV sesuai RFC 4180: field dipisah koma, baris dipisah `\n` atau `\r\n`,
/// field dengan `"..."` boleh memuat koma, baris baru, maupun `""` yang berarti satu karakter kutip literal.
pub fn parse_csv_rfc4180(input: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    let _ = chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' => {
                    if field.trim().is_empty() {
                        field.clear();
                        in_quotes = true;
                    } else {
                        field.push(ch);
                    }
                }
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        let _ = chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                other => field.push(other),
            }
        }
    }

    // Baris terakhir yang tidak diakhiri baris baru (jangan tambah baris kosong kalau file sudah diakhiri newline).
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    // Buang baris-baris yang seluruhnya kosong.
    rows.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    rows
}

fn normalize_header(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    let mut out = String::new();
    let mut last_us = false;
    for ch in lower.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_us = false;
        } else if !last_us {
            out.push('_');
            last_us = true;
        }
    }
    out.trim_matches('_').to_string()
}

fn compact_key(normalized: &str) -> String {
    normalized.chars().filter(|c| *c != '_').collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetractionRecord {
    pub doi: String,
    pub status: RetractionStatus,
    pub title: String,
    pub reason: String,
    pub nature_label: String,
    pub record_date: String,
}

#[derive(Debug, Clone, Default)]
pub struct RetractionWatchIndex {
    by_doi: HashMap<String, RetractionRecord>,
    pub source_label: String,
    pub skipped_rows_without_doi: usize,
}

impl RetractionWatchIndex {
    pub fn len(&self) -> usize {
        self.by_doi.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_doi.is_empty()
    }

    pub fn from_csv_str(text: &str, source_label: &str) -> Result<Self, AuditError> {
        let rows = parse_csv_rfc4180(text);
        if rows.is_empty() {
            return Ok(Self {
                source_label: source_label.to_string(),
                ..Self::default()
            });
        }
        let header = rows.first().cloned().unwrap_or_default();
        let mut col_map: HashMap<String, usize> = HashMap::new();
        for (idx, h) in header.iter().enumerate() {
            let key = compact_key(&normalize_header(h));
            col_map.entry(key).or_insert(idx);
        }

        let find_col = |candidates: &[&str]| -> Option<usize> {
            for c in candidates {
                if let Some(i) = col_map.get(*c) {
                    return Some(*i);
                }
            }
            None
        };

        let doi_col = find_col(&["originalpaperdoi", "doi", "retractiondoi", "doi_original"]);
        let nature_col = find_col(&["retractionnature", "nature", "status", "jenis"]);
        let reason_col = find_col(&["reason", "reasons", "alasan"]);
        let title_col = find_col(&["title", "originalpapertitle", "papertitle", "judul"]);
        let date_col = find_col(&["retractiondate", "date", "originalpaperdate"]);

        let doi_col = doi_col.ok_or_else(|| {
            AuditError::Format(
                "CSV Retraction Watch tidak memiliki kolom DOI (OriginalPaperDOI / doi) pada baris pertama (header)."
                    .to_string(),
            )
        })?;

        let mut by_doi = HashMap::new();
        let mut skipped = 0_usize;

        for r in rows.iter().skip(1) {
            let raw_doi = r.get(doi_col).map(String::as_str).unwrap_or("").trim();
            // Beberapa baris memuat beberapa DOI dipisah titik koma (pemimpin DOI pertama, atau semuanya? Simpan tiap DOI unik).
            let parts: Vec<&str> = raw_doi
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            let valid_norms: Vec<String> = parts
                .iter()
                .filter_map(|p| normalize_doi(p))
                .filter(|d| !d.is_empty())
                .collect();

            if valid_norms.is_empty() {
                skipped += 1;
                continue;
            }

            let nature_raw = nature_col
                .and_then(|c| r.get(c))
                .map(String::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let nl = nature_raw.to_ascii_lowercase();
            if nl.contains("reinstatement") {
                skipped += 1;
                continue;
            }
            let (status, label) = if nl.contains("expression of concern")
                || nl.contains("expression_of_concern")
                || nl.contains("eoc")
            {
                (
                    RetractionStatus::ExpressionOfConcern,
                    "Expression of Concern",
                )
            } else if nl.contains("correction") || nl.contains("corrected") {
                (RetractionStatus::Corrected, "Correction")
            } else {
                // Default Retraction Watch `RetractionNature = "Retraction"` maupun kosong pada dataset retraksi murni.
                (RetractionStatus::Retracted, "Retraction")
            };

            let reason = reason_col
                .and_then(|c| r.get(c))
                .map(String::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let title = title_col
                .and_then(|c| r.get(c))
                .map(String::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let date = date_col
                .and_then(|c| r.get(c))
                .map(String::as_str)
                .unwrap_or("")
                .trim()
                .to_string();

            let note_text = if reason.is_empty() {
                format!("Tercatat di snapshot Retraction Watch ({label}).")
            } else {
                format!("Retraction Watch ({label}): {reason}")
            };

            for nd in valid_norms {
                by_doi
                    .entry(nd.clone())
                    .or_insert_with(|| RetractionRecord {
                        doi: nd,
                        status,
                        title: title.clone(),
                        reason: note_text.clone(),
                        nature_label: label.to_string(),
                        record_date: date.clone(),
                    });
            }
        }

        Ok(Self {
            by_doi,
            source_label: source_label.to_string(),
            skipped_rows_without_doi: skipped,
        })
    }

    pub fn from_csv_path(path: &Path) -> Result<Self, AuditError> {
        let mut f = std::fs::File::open(path).map_err(|e| AuditError::Io {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| AuditError::Io {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let text = sitasirs_formats::decode_reference_bytes(&buf);
        let label = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        Self::from_csv_str(&text, &label)
    }

    pub fn lookup_doi(&self, doi: &str) -> Option<&RetractionRecord> {
        let nd = normalize_doi(doi)?;
        self.by_doi.get(&nd)
    }

    /// Menerapkan status retraksi ke slice referensi di memori. Mengembalikan jumlah item yang terkena flag.
    pub fn apply_to_slice(&self, refs: &mut [Reference]) -> usize {
        let mut hit = 0_usize;
        for r in refs.iter_mut() {
            if let Some(rec) = self.lookup_doi(&r.doi) {
                r.retraction_status = rec.status;
                r.retraction_note = rec.reason.clone();
                hit += 1;
            }
        }
        hit
    }

    /// Memeriksa daftar referensi; bila `persist_to_db` true, menyimpan perubahan status ke database (`set_retraction_status`).
    /// Menerapkan ke `LibraryDb` (`&mut LibraryDb`) sekaligus memperbarui slice di memori.
    pub fn apply_and_save(
        &self,
        refs: &mut [Reference],
        db: &mut sitasirs_storage::LibraryDb,
    ) -> Result<RetractionCheckReport, AuditError> {
        let mut report = RetractionCheckReport {
            checked_count: refs.len(),
            ..RetractionCheckReport::default()
        };
        for r in refs.iter_mut() {
            if let Some(rec) = self.lookup_doi(&r.doi) {
                r.retraction_status = rec.status;
                r.retraction_note = rec.reason.clone();
                db.set_retraction_status(&r.id, rec.status, &rec.reason)?;
                report.matched_count += 1;
                report.flagged_reference_ids.push(r.id.clone());
            }
        }
        Ok(report)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetractionCheckReport {
    pub checked_count: usize,
    pub matched_count: usize,
    pub flagged_reference_ids: Vec<String>,
}
