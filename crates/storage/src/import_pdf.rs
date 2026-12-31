//! Penautan dan penyalinan file PDF ke folder data portabel (`pdfs/`) dengan path relatif, SHA-256 dan anti-tabrakan `_2`/`_3`.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};
use sitasirs_core_model::{
    Attachment, DataLayout, atomic_write, generate_id, normalize_relative_pdf_path, now_iso8601,
};

use crate::{LibraryDb, StorageError};

/// Mengubah byte menjadi string hex huruf kecil (`0xAB` → `"ab"`).
pub fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Menghitung SHA-256 hex dari byte.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_lower(&hasher.finalize())
}

/// Membersihkan nama file PDF dasar agar aman di Windows dan panjang wajar (`MAX_PATH` dijaga di `pdf-pipeline`).
pub fn sanitize_pdf_filename_stem(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c if c.is_whitespace() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim_matches(['_', '.', ' ']).to_string();
    let upper = trimmed.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.starts_with("COM")
            && upper[3..].len() == 1
            && matches!(upper.as_bytes()[3], b'1'..=b'9'))
        || (upper.starts_with("LPT")
            && upper[3..].len() == 1
            && matches!(upper.as_bytes()[3], b'1'..=b'9'));
    let stem = if reserved || trimmed.is_empty() {
        format!("{trimmed}_dokumen")
    } else {
        trimmed
    };
    stem.chars().take(90).collect()
}

/// Menyalin file PDF dari jalur eksternal ke folder data (`pdfs/` datar atau `pdfs/{year}/`) dan mengembalikan path relatifnya.
/// Path relatif ini aman disimpan di SQLite; bila sudah ada file bernama sama dengan isi berbeda, ditambahkan `_2`, `_3`, dst.
pub fn link_pdf_copy_into_layout(
    layout: &DataLayout,
    source_pdf: &Path,
    year: Option<i32>,
    subfolder_by_year: bool,
) -> Result<(String, String, u64), StorageError> {
    let bytes = fs::read(source_pdf).map_err(|e| StorageError::io(source_pdf, e))?;
    if !bytes.starts_with(b"%PDF-") {
        return Err(StorageError::Model(
            sitasirs_core_model::ModelError::InvalidRelativePath {
                value: source_pdf.display().to_string(),
                reason: "File yang dipilih bukan PDF sah (5 byte pertama bukan %PDF-)".to_string(),
            },
        ));
    }
    let sha = sha256_hex(&bytes);
    let original_stem = source_pdf.file_stem().map_or_else(
        || "dokumen".to_string(),
        |s| s.to_string_lossy().into_owned(),
    );
    let clean_stem = sanitize_pdf_filename_stem(&original_stem);

    let subfolder_rel = if subfolder_by_year {
        if let Some(y) = year.filter(|y| (1800..=2200).contains(y)) {
            format!("pdfs/{y}")
        } else {
            "pdfs".to_string()
        }
    } else {
        "pdfs".to_string()
    };
    let target_dir = layout.root.join(&subfolder_rel);
    fs::create_dir_all(&target_dir).map_err(|e| StorageError::io(&target_dir, e))?;

    let mut candidate_name = format!("{clean_stem}.pdf");
    let mut counter = 2_u32;
    loop {
        let candidate_path = target_dir.join(&candidate_name);
        if !candidate_path.exists() {
            break;
        }
        // Jika isi file yang sudah ada identik secara biner, gunakan file itu saja (tidak perlu dobel di disk!).
        if let Ok(existing) = fs::read(&candidate_path)
            && sha256_hex(&existing) == sha
        {
            let rel = format!("{subfolder_rel}/{candidate_name}");
            let clean_rel = normalize_relative_pdf_path(&rel)?;
            return Ok((clean_rel, sha, bytes.len() as u64));
        }
        candidate_name = format!("{clean_stem}_{counter}.pdf");
        counter += 1;
    }

    let final_path = target_dir.join(&candidate_name);
    // Tulis atomik (file.tmp -> rename) — pastikan flush+rename aman.
    atomic_write(&final_path, &bytes)?;
    let rel = normalize_relative_pdf_path(&format!("{subfolder_rel}/{candidate_name}"))?;
    Ok((rel, sha, bytes.len() as u64))
}

impl LibraryDb {
    /// Menyalin PDF lokal ke folder data dan mencatatnya di tabel `attachments` dengan **relative path**.
    pub fn attach_pdf_from_disk(
        &mut self,
        reference_id: &str,
        source_pdf: &Path,
        year_subfolder: bool,
        page_count: Option<u32>,
        is_scanned: bool,
    ) -> Result<Attachment, StorageError> {
        let reference = self
            .get_reference(reference_id)?
            .ok_or_else(|| StorageError::ReferenceNotFound(reference_id.to_string()))?;
        let layout = DataLayout::new(&self.data_root);
        let (relative_path, sha256, file_size) =
            link_pdf_copy_into_layout(&layout, source_pdf, reference.year, year_subfolder)?;

        // Bila attachment dengan relative_path itu sudah ditautkan ke referensi ini, perbarui metadata hash-nya saja.
        let existing_id: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM attachments WHERE reference_id = ?1 AND relative_path = ?2",
                rusqlite::params![reference_id, relative_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(StorageError::from)?;

        let original_filename = source_pdf.file_name().map_or_else(
            || format!("{}.pdf", relative_path),
            |s| s.to_string_lossy().into_owned(),
        );
        let att = Attachment {
            id: existing_id.unwrap_or_else(generate_id),
            reference_id: reference_id.to_string(),
            kind: "pdf".to_string(),
            relative_path,
            original_filename,
            sha256,
            file_size,
            page_count,
            is_scanned,
            extracted_text_indexed: false,
            added_at: now_iso8601(),
        };
        self.save_attachment(&att)?;
        Ok(att)
    }

    /// Menyimpan baris lampiran ke tabel `attachments` (memvalidasi `relative_path` agar tidak ada `..` maupun absolut).
    pub fn save_attachment(&self, att: &Attachment) -> Result<(), StorageError> {
        let clean_rel = normalize_relative_pdf_path(&att.relative_path)?;
        self.conn.execute(
            r#"INSERT INTO attachments (
                id, reference_id, kind, relative_path, original_filename, sha256, file_size,
                page_count, is_scanned, extracted_text_indexed, added_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(id) DO UPDATE SET
                reference_id = excluded.reference_id, kind = excluded.kind,
                relative_path = excluded.relative_path, original_filename = excluded.original_filename,
                sha256 = excluded.sha256, file_size = excluded.file_size, page_count = excluded.page_count,
                is_scanned = excluded.is_scanned, extracted_text_indexed = excluded.extracted_text_indexed"#,
            rusqlite::params![
                att.id,
                att.reference_id,
                att.kind,
                clean_rel,
                att.original_filename,
                att.sha256,
                i64::try_from(att.file_size).unwrap_or(0),
                att.page_count.map(i64::from),
                i64::from(att.is_scanned),
                i64::from(att.extracted_text_indexed),
                att.added_at,
            ],
        )?;
        Ok(())
    }

    pub fn attachments_for(&self, reference_id: &str) -> Result<Vec<Attachment>, StorageError> {
        self.query_attachments(
            "WHERE reference_id = ?1 ORDER BY added_at ASC, rowid ASC",
            rusqlite::params![reference_id],
        )
    }

    pub fn all_attachments(&self) -> Result<Vec<Attachment>, StorageError> {
        self.query_attachments("ORDER BY added_at ASC", [])
    }

    fn query_attachments(
        &self,
        where_sql: &str,
        params: impl rusqlite::Params,
    ) -> Result<Vec<Attachment>, StorageError> {
        let sql = format!(
            "SELECT id, reference_id, kind, relative_path, original_filename, sha256, file_size, page_count, is_scanned, extracted_text_indexed, added_at FROM attachments {where_sql}"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params, |row| {
            Ok(Attachment {
                id: row.get(0)?,
                reference_id: row.get(1)?,
                kind: row.get(2)?,
                relative_path: row.get(3)?,
                original_filename: row.get(4)?,
                sha256: row.get(5)?,
                file_size: row.get::<_, i64>(6)?.max(0) as u64,
                page_count: row.get::<_, Option<i64>>(7)?.map(|p| p as u32),
                is_scanned: row.get::<_, i64>(8)? != 0,
                extracted_text_indexed: row.get::<_, i64>(9)? != 0,
                added_at: row.get(10)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Melepas satu lampiran **dan** menyegarkan indeks FTS referensinya.
    ///
    /// Tanpa penyegaran ini, pencarian penuh-teks tetap mengembalikan referensi karena masih
    /// "cocok" pada teks PDF yang sudah dilepas (audit A-P0-04).
    pub fn remove_attachment(&self, attachment_id: &str) -> Result<(), StorageError> {
        let reference_id: Option<String> = self
            .conn
            .prepare("SELECT reference_id FROM attachments WHERE id = ?1")?
            .query_row(rusqlite::params![attachment_id], |r| r.get(0))
            .optional()?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM attachments WHERE id = ?1",
            rusqlite::params![attachment_id],
        )?;
        if let Some(rid) = reference_id {
            crate::helpers::tx_refresh_fts(&tx, &rid)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Menyimpan teks PDF hasil ekstraksi PDFium dan mengindekskannya ke `references_fts` (`pdf_text`).
    pub fn set_attachment_extracted_text(
        &self,
        attachment_id: &str,
        text: &str,
    ) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO pdf_texts (attachment_id, text_content) VALUES (?1, ?2) ON CONFLICT(attachment_id) DO UPDATE SET text_content = excluded.text_content",
            rusqlite::params![attachment_id, text],
        )?;
        let mut stmt = self
            .conn
            .prepare("SELECT reference_id FROM attachments WHERE id = ?1")?;
        let ref_id: Option<String> = stmt
            .query_row(rusqlite::params![attachment_id], |r| r.get(0))
            .optional()?;
        self.conn.execute(
            "UPDATE attachments SET extracted_text_indexed = ?1 WHERE id = ?2",
            rusqlite::params![i64::from(!text.trim().is_empty()), attachment_id],
        )?;
        if let Some(rid) = ref_id {
            let tx = self.conn.unchecked_transaction()?;
            crate::helpers::tx_refresh_fts(&tx, &rid)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn attachment_extracted_text(&self, attachment_id: &str) -> Result<String, StorageError> {
        let s: Option<String> = self
            .conn
            .query_row(
                "SELECT text_content FROM pdf_texts WHERE attachment_id = ?1",
                rusqlite::params![attachment_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(s.unwrap_or_default())
    }

    pub fn find_references_by_pdf_sha256(
        &self,
        sha256: &str,
    ) -> Result<Vec<sitasirs_core_model::Reference>, StorageError> {
        let sql = "SELECT DISTINCT r.id FROM \"references\" r JOIN attachments a ON a.reference_id = r.id WHERE a.sha256 = ?1 AND r.is_trashed = 0";
        let mut stmt = self.conn.prepare(sql)?;
        let ids = stmt.query_map(rusqlite::params![sha256], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for id in ids {
            if let Some(r) = self.get_reference(&id?)? {
                out.push(r);
            }
        }
        Ok(out)
    }
}

/// Mengambil folder lokal target (`PathBuf`) dari lampiran relatif secara aman.
pub fn attachment_disk_path(
    layout: &DataLayout,
    att: &Attachment,
) -> Result<PathBuf, StorageError> {
    Ok(layout.resolve_stored_relative(&att.relative_path)?)
}
