//! Implementasi `LibraryDb`: koneksi, CRUD referensi, pencarian FTS5, koleksi, tag, smart folder, catatan, trash, undo/redo.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use sitasirs_core_model::{
    Collection, FilterContext, Note, ReadingStatus, Reference, RetractionStatus, SmartFilter,
    SmartFolder, VerificationStatus, builtin_smart_folders, current_utc_year,
    normalize_relative_pdf_path, now_iso8601,
};

use crate::helpers::{
    BulkImportSummary, DuplicatePair, ListScope, REF_COLS, build_undo_snapshot,
    collect_descendant_ids, duplicate_reference_ids, hydrate_references, load_all_collections_map,
    load_collection_ids_for, load_reference_by_id, notes_for_ref_conn, push_undo_entry,
    read_reference_row, reserve_unique_citekey, tx_rebuild_fts_all, tx_refresh_fts,
    tx_write_reference,
};
use crate::schema::{apply_pragmas, run_migrations};
use crate::{LibraryDb, StorageError};

impl LibraryDb {
    /// Membuka atau membuat `library.sqlite` di `data_root`, membuat sub-folder portabel standar,
    /// menyalakan WAL, foreign_keys, busy_timeout 5000, dan menjalankan migrasi.
    pub fn open(data_root: &Path) -> Result<Self, StorageError> {
        let layout = sitasirs_core_model::DataLayout::new(data_root);
        layout.ensure_initialized()?;
        let conn = Connection::open(layout.sqlite_path())?;
        apply_pragmas(&conn)?;
        run_migrations(&conn)?;
        seed_builtin_smart_folders(&conn)?;
        // Riwayat undo dipulihkan dari `undo_log` agar "Batalkan" tetap bekerja setelah
        // aplikasi dibuka ulang (audit A-P2-04).
        let undo_stack = crate::helpers::load_recent_undo_snapshots(&conn, 200)?;
        Ok(Self {
            conn,
            data_root: data_root.to_path_buf(),
            undo_stack,
            redo_stack: Vec::new(),
        })
    }

    /// Referensi ke koneksi (berguna untuk pemeriksaan pragma di test dan audit kesehatan DB).
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Menjalankan `PRAGMA wal_checkpoint(TRUNCATE);` agar file `-wal` dikosongkan saat aplikasi ditutup.
    pub fn checkpoint_wal(&self) -> Result<(), StorageError> {
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    /// Menutup database secara bersih dengan checkpoint WAL. Memanggil `checkpoint_wal` satu kali lagi adalah idempoten.
    pub fn close_clean(self) -> Result<(), StorageError> {
        self.checkpoint_wal()?;
        Ok(())
    }

    pub(crate) fn record_undo(&mut self, label: &str, ids: &[String]) -> Result<(), StorageError> {
        if ids.is_empty() {
            return Ok(());
        }
        let snap = build_undo_snapshot(&self.conn, label, ids)?;
        self.undo_stack.push(snap.clone());
        if self.undo_stack.len() > 200 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        push_undo_entry(&self.conn, &snap)?;
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Jumlah langkah undo yang tersedia (dipakai uji regresi operasi massal dan tombol Batalkan pada toast).
    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    /// Jumlah langkah redo yang tersedia.
    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn undo(&mut self) -> Result<Option<String>, StorageError> {
        let Some(snap) = self.undo_stack.pop() else {
            return Ok(None);
        };
        let reverse = build_undo_snapshot(&self.conn, &snap.label, &snap.affected_ids)?;
        self.apply_snapshot(&snap)?;
        self.redo_stack.push(reverse);
        Ok(Some(snap.label))
    }

    pub fn redo(&mut self) -> Result<Option<String>, StorageError> {
        let Some(snap) = self.redo_stack.pop() else {
            return Ok(None);
        };
        let before = build_undo_snapshot(&self.conn, &snap.label, &snap.affected_ids)?;
        self.apply_snapshot(&snap)?;
        self.undo_stack.push(before);
        Ok(Some(snap.label))
    }

    fn apply_snapshot(&self, snap: &crate::helpers::UndoSnapshot) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        let present: HashSet<&str> = snap
            .entries
            .iter()
            .map(|e| e.reference.id.as_str())
            .collect();
        for id in &snap.affected_ids {
            if !present.contains(id.as_str()) {
                tx.execute("DELETE FROM \"references\" WHERE id = ?1", params![id])?;
            }
        }
        for id in &snap.affected_ids {
            // Lepas attachment/catatan yang saat ini menempel di referensi terkait (mis. hasil pindah saat merge).
            tx.execute("DELETE FROM notes WHERE reference_id = ?1", params![id])?;
            tx.execute(
                "DELETE FROM attachments WHERE reference_id = ?1",
                params![id],
            )?;
        }
        for entry in &snap.entries {
            tx_write_reference(&tx, &entry.reference, Some(&entry.collection_ids))?;
        }
        for entry in &snap.entries {
            for att in &entry.attachments {
                tx.execute(
                    r#"INSERT OR REPLACE INTO attachments (
                        id, reference_id, kind, relative_path, original_filename, sha256, file_size,
                        page_count, is_scanned, extracted_text_indexed, added_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"#,
                    params![
                        att.id,
                        att.reference_id,
                        att.kind,
                        att.relative_path,
                        att.original_filename,
                        att.sha256,
                        i64::try_from(att.file_size).unwrap_or(0),
                        att.page_count.map(i64::from),
                        i64::from(att.is_scanned),
                        i64::from(att.extracted_text_indexed),
                        att.added_at
                    ],
                )?;
            }
            for (att_id, txt) in &entry.pdf_texts {
                tx.execute(
                    "INSERT OR REPLACE INTO pdf_texts (attachment_id, text_content) VALUES (?1, ?2)",
                    params![att_id, txt],
                )?;
            }
            for n in &entry.notes {
                tx.execute(
                    "INSERT OR REPLACE INTO notes (id, reference_id, page_number, quoted_text, content_md, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        n.id, n.reference_id, n.page_number.map(i64::from), n.quoted_text.as_deref().unwrap_or(""),
                        n.content_md, n.color, n.created_at, n.updated_at
                    ],
                )?;
            }
        }
        // Undo/redo massal: menyegarkan FTS per id berarti O(ids × ukuran indeks) karena
        // `DELETE ... WHERE reference_id = ?` pada kolom `UNINDEXED` memindai seluruh tabel FTS.
        // Di atas ambang ini, indeks dibangun ulang sekali jalan (audit A-P4-09).
        const AMBANG_REBUILD_FTS: usize = 32;
        if snap.affected_ids.len() > AMBANG_REBUILD_FTS {
            tx_rebuild_fts_all(&tx)?;
        } else {
            for id in &snap.affected_ids {
                tx_refresh_fts(&tx, id)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Menyimpan satu referensi (INSERT atau UPDATE) dalam satu transaksi beserta penulis, tag, dan sinkronisasi FTS5.
    pub fn save_reference(&mut self, reference: &mut Reference) -> Result<(), StorageError> {
        self.record_undo("Simpan referensi", std::slice::from_ref(&reference.id))?;
        let mut used_citekeys = self.current_citekey_set()?;
        reserve_unique_citekey(&mut used_citekeys, reference);
        reference.updated_at = now_iso8601();
        let tx = self.conn.transaction()?;
        tx_write_reference(&tx, reference, None)?;
        tx.commit()?;
        Ok(())
    }

    /// Menyimpan referensi lengkap dengan daftar `collection_ids` (menggantikan relasi koleksi dengan yang diberikan).
    pub fn save_reference_with_collections(
        &mut self,
        reference: &mut Reference,
        collection_ids: &[String],
    ) -> Result<(), StorageError> {
        self.record_undo(
            "Simpan referensi dan koleksi",
            std::slice::from_ref(&reference.id),
        )?;
        let mut used_citekeys = self.current_citekey_set()?;
        reserve_unique_citekey(&mut used_citekeys, reference);
        reference.updated_at = now_iso8601();
        let tx = self.conn.transaction()?;
        tx_write_reference(&tx, reference, Some(collection_ids))?;
        tx.commit()?;
        Ok(())
    }

    /// Memasukkan daftar referensi hasil impor berkas dengan *deduplikasi* DOI (sudah ada di perpustakaan → tidak menggandakan).
    /// Bila `target_collection_id` diberikan, item baru (maupun yang sudah ada tapi ditemukan duplikatnya) ditautkan ke folder tersebut.
    pub fn import_references_batch(
        &mut self,
        references: &[Reference],
        target_collection_id: Option<&str>,
    ) -> Result<BulkImportSummary, StorageError> {
        let mut summary = BulkImportSummary::default();
        if references.is_empty() {
            return Ok(summary);
        }
        let mut used_citekeys = self.current_citekey_set()?;
        let tx = self.conn.transaction()?;
        for incoming in references {
            if incoming.title.trim().is_empty() && incoming.doi.trim().is_empty() {
                summary.skipped_invalid += 1;
                continue;
            }
            let mut item = incoming.clone();
            item.doi = sitasirs_id_norm::normalize_doi(&item.doi)
                .unwrap_or_else(|| item.doi.trim().trim_end_matches('.').to_ascii_lowercase());
            // Cek DOI duplikat terlebih dahulu pada database aktif.
            let existing_id: Option<String> = if item.doi.is_empty() {
                None
            } else {
                tx.query_row(
                    "SELECT id FROM \"references\" WHERE is_trashed = 0 AND doi = ?1 COLLATE NOCASE LIMIT 1",
                    params![item.doi],
                    |r| r.get(0),
                )
                .optional()?
            };
            if let Some(existing) = existing_id {
                summary.merged_into_existing += 1;
                if let Some(cid) = target_collection_id {
                    tx.execute(
                        "INSERT OR IGNORE INTO reference_collections (reference_id, collection_id) VALUES (?1, ?2)",
                        params![existing, cid],
                    )?;
                }
                continue;
            }
            // Hindari juga tabrakan DOI dengan item lain di batch yang sama — cek lewat tabel setelah insert sebelumnya.
            let mut new_item = item.clone();
            // Bila id sudah ada (mis. ekspor dari perpustakaan lain yang membawa UUID sama), buatkan id baru agar tidak menimpa item lain.
            let id_exists: Option<i64> = tx
                .query_row(
                    "SELECT 1 FROM \"references\" WHERE id = ?1",
                    params![new_item.id],
                    |r| r.get(0),
                )
                .optional()?;
            if id_exists.is_some() {
                new_item.id = sitasirs_core_model::generate_id();
            }
            if new_item.citekey.trim().is_empty() {
                let fams: Vec<String> = new_item.first_author_family().into_iter().collect();
                new_item.citekey = sitasirs_id_norm::generate_citekey(
                    "{author}{year}{firstword}",
                    &fams,
                    new_item.year,
                    &new_item.title,
                );
            }
            reserve_unique_citekey(&mut used_citekeys, &mut new_item);
            let initial_cols: Option<Vec<String>> =
                target_collection_id.map(|c| vec![c.to_string()]);
            tx_write_reference(&tx, &new_item, initial_cols.as_deref())?;
            summary.inserted += 1;
            summary.inserted_ids.push(new_item.id.clone());
        }
        tx.commit()?;
        Ok(summary)
    }

    fn current_citekey_set(&self) -> Result<HashSet<String>, StorageError> {
        let mut stmt = self.conn.prepare("SELECT citekey FROM \"references\"")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut set = HashSet::new();
        for r in rows {
            set.insert(r?.to_ascii_lowercase());
        }
        Ok(set)
    }

    /// Menghapus satu referensi secara permanen (biasanya dipanggil setelah *Move to Trash* lalu *Empty Trash*).
    ///
    /// Fungsi ini **hanya** menghapus baris database. Untuk menghapus referensi *beserta* berkas
    /// lampirannya, gunakan [`LibraryDb::purge_reference`] (audit A-P0-03).
    pub fn delete_reference_permanently(&mut self, id: &str) -> Result<(), StorageError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM \"references\" WHERE id = ?1", params![id])?;
        tx.execute(
            "DELETE FROM references_fts WHERE reference_id = ?1",
            params![id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Menghapus referensi secara permanen **dan** mengembalikan daftar berkas miliknya yang kini yatim.
    ///
    /// Pemanggil (lapisan UI) yang mengeksekusi penghapusan berkas fisik **setelah** transaksi commit,
    /// sehingga kegagalan I/O tidak pernah membatalkan integritas database. Berkas yang masih dirujuk
    /// baris `attachments` lain tidak ikut dikembalikan (audit A-P0-03).
    pub fn purge_reference(&mut self, id: &str) -> Result<Vec<PathBuf>, StorageError> {
        let rels = self.attachment_relative_paths_for(id)?;
        self.delete_reference_permanently(id)?;
        self.owned_files_from_relative_paths(&rels)
    }

    /// Versi massal [`LibraryDb::purge_reference`] — satu lintasan untuk banyak id (audit A-P0-03).
    pub fn purge_references(&mut self, ids: &[String]) -> Result<Vec<PathBuf>, StorageError> {
        let mut rels = Vec::new();
        for id in ids {
            rels.extend(self.attachment_relative_paths_for(id)?);
        }
        for id in ids {
            self.delete_reference_permanently(id)?;
        }
        self.owned_files_from_relative_paths(&rels)
    }

    fn attachment_relative_paths_for(&self, id: &str) -> Result<Vec<String>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT relative_path FROM attachments WHERE reference_id = ?1")?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn owned_files_from_relative_paths(
        &self,
        rels: &[String],
    ) -> Result<Vec<PathBuf>, StorageError> {
        let mut files: Vec<PathBuf> = Vec::new();
        for rel in rels {
            if self.attachment_path_still_referenced(rel)? {
                continue;
            }
            let Ok(clean_rel) = normalize_relative_pdf_path(rel) else {
                continue;
            };
            let full = self.data_root.join(clean_rel);
            if full.starts_with(&self.data_root) && !files.contains(&full) {
                files.push(full);
            }
        }
        Ok(files)
    }

    /// Memindai folder `pdfs/` dan mengembalikan berkas yang tidak lagi dirujuk tabel `attachments`.
    ///
    /// Dipakai tombol "Pindai berkas yatim" pada jendela Alat (audit A-P0-03): berkas hasil
    /// penghapusan lama/manual dapat dibersihkan tanpa menyentuh berkas yang masih dipakai.
    pub fn find_orphan_attachment_files(&self) -> Result<Vec<PathBuf>, StorageError> {
        let mut known: HashSet<String> = HashSet::new();
        {
            let mut stmt = self.conn.prepare("SELECT relative_path FROM attachments")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for rel in rows {
                if let Ok(clean) = normalize_relative_pdf_path(&rel?) {
                    known.insert(clean);
                }
            }
        }
        let pdfs_root = self.data_root.join("pdfs");
        let mut orphans = Vec::new();
        collect_orphan_files(&pdfs_root, &self.data_root, &known, &mut orphans);
        orphans.sort();
        Ok(orphans)
    }

    pub fn get_reference(&self, id: &str) -> Result<Option<Reference>, StorageError> {
        load_reference_by_id(&self.conn, id)
    }

    /// Mengambil daftar referensi sesuai `ListScope` (mengambil penulis dan tag tanpa query berulang per baris).
    pub fn list_references(&self, scope: ListScope) -> Result<Vec<Reference>, StorageError> {
        let base_cols = REF_COLS;
        let sql = match &scope {
            ListScope::All => format!(
                "SELECT {base_cols} FROM \"references\" r WHERE r.is_trashed = 0 ORDER BY r.created_at DESC, r.rowid ASC"
            ),
            ListScope::Trash => format!(
                "SELECT {base_cols} FROM \"references\" r WHERE r.is_trashed = 1 ORDER BY r.trashed_at DESC"
            ),
            ListScope::Unfiled => format!(
                "SELECT {base_cols} FROM \"references\" r WHERE r.is_trashed = 0 \
                 AND NOT EXISTS (SELECT 1 FROM reference_collections rc WHERE rc.reference_id = r.id) ORDER BY r.created_at DESC"
            ),
            ListScope::RecentlyAdded => format!(
                "SELECT {base_cols} FROM \"references\" r WHERE r.is_trashed = 0 AND r.created_at >= ?1 ORDER BY r.created_at DESC"
            ),
            ListScope::Collection { .. } => String::new(),
        };

        let mut refs = match &scope {
            ListScope::Collection {
                collection_id,
                include_subfolders,
            } => {
                let col_ids = if *include_subfolders {
                    let pairs = load_all_collections_map(&self.conn)?;
                    collect_descendant_ids(&pairs, collection_id)
                } else {
                    vec![collection_id.clone()]
                };
                if col_ids.is_empty() {
                    Vec::new()
                } else {
                    let placeholders: Vec<String> =
                        (1..=col_ids.len()).map(|i| format!("?{i}")).collect();
                    let sql_c = format!(
                        "SELECT {base_cols} FROM \"references\" r \
                         WHERE r.is_trashed = 0 AND r.id IN (SELECT reference_id FROM reference_collections WHERE collection_id IN ({})) \
                         ORDER BY r.created_at DESC, r.rowid ASC",
                        placeholders.join(", ")
                    );
                    let mut stmt = self.conn.prepare(&sql_c)?;
                    let params_vec: Vec<&dyn rusqlite::types::ToSql> = col_ids
                        .iter()
                        .map(|s| s as &dyn rusqlite::types::ToSql)
                        .collect();
                    let rows = stmt.query_map(params_vec.as_slice(), read_reference_row)?;
                    rows.collect::<Result<Vec<_>, _>>()?
                }
            }
            ListScope::RecentlyAdded => {
                let cutoff = sitasirs_core_model::iso8601_from_unix_seconds(
                    sitasirs_core_model::unix_seconds_now() - 7 * 86_400,
                );
                let mut stmt = self.conn.prepare(&sql)?;
                let rows = stmt.query_map(params![cutoff], read_reference_row)?;
                rows.collect::<Result<Vec<_>, _>>()?
            }
            _ => {
                let mut stmt = self.conn.prepare(&sql)?;
                let rows = stmt.query_map([], read_reference_row)?;
                rows.collect::<Result<Vec<_>, _>>()?
            }
        };
        hydrate_references(&self.conn, &mut refs)?;
        Ok(refs)
    }

    /// Pencarian FTS5 (`references_fts`) untuk judul, penulis, abstrak, jurnal, DOI, citekey, tag, catatan, dan teks PDF.
    /// Semua kata pengguna di-escape aman ke tanda kutip ganda (`"kata"*`) sehingga karakter seperti `(` atau `"` tidak memicu error FTS5.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Reference>, StorageError> {
        let limit_i64 = i64::try_from(limit).unwrap_or(500).clamp(1, 100_000);
        let q = query.trim();
        if q.is_empty() {
            // Kueri kosong tidak boleh memindai/mengembalikan seluruh pustaka (audit A-P2-05).
            let mut semua = self.list_references(ListScope::All)?;
            semua.truncate(usize::try_from(limit_i64).unwrap_or(500));
            return Ok(semua);
        }
        // Prioritas bila input adalah DOI persis.
        if let Some(doi) = sitasirs_id_norm::normalize_doi(q) {
            let by_doi = self.list_by_exact_doi(&doi)?;
            if !by_doi.is_empty() {
                return Ok(by_doi
                    .into_iter()
                    .take(usize::try_from(limit_i64).unwrap_or(500))
                    .collect());
            }
        }

        let words: Vec<String> = q
            .split(|c: char| !c.is_alphanumeric())
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .take(12)
            .map(str::to_string)
            .collect();

        let mut refs = if words.is_empty() {
            // Kueri simbol saja: gunakan LIKE sederhana pada judul.
            let like = format!("%{q}%");
            let sql = format!(
                "SELECT {REF_COLS} FROM \"references\" r WHERE r.is_trashed = 0 AND r.title LIKE ?1 ORDER BY r.created_at DESC LIMIT ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![like, limit_i64], read_reference_row)?;
            rows.collect::<Result<Vec<_>, _>>()?
        } else {
            let match_expr = words
                .iter()
                .map(|w| format!("\"{w}\"*"))
                .collect::<Vec<_>>()
                .join(" AND ");
            let sql = format!(
                "SELECT {REF_COLS} FROM \"references\" r \
                 WHERE r.is_trashed = 0 AND r.id IN (SELECT reference_id FROM references_fts WHERE references_fts MATCH ?1) \
                 ORDER BY r.created_at DESC LIMIT ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![match_expr, limit_i64], read_reference_row)?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        hydrate_references(&self.conn, &mut refs)?;
        Ok(refs)
    }

    pub fn list_by_exact_doi(&self, doi: &str) -> Result<Vec<Reference>, StorageError> {
        let clean = doi.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT {REF_COLS} FROM \"references\" r WHERE r.is_trashed = 0 AND r.doi = ?1 COLLATE NOCASE ORDER BY r.updated_at DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![clean], read_reference_row)?;
        let mut refs = rows.collect::<Result<Vec<_>, _>>()?;
        hydrate_references(&self.conn, &mut refs)?;
        Ok(refs)
    }

    pub fn count_references(&self) -> Result<i64, StorageError> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM \"references\" WHERE is_trashed = 0",
            [],
            |r| r.get(0),
        )?)
    }

    /// Seluruh angka sidebar dalam satu rangkaian kueri agregat (audit `A-P2-01`).
    ///
    /// Menggantikan pola N+1 di `refresh_sidebar` (satu `list_references` per koleksi) dengan
    /// satu `GROUP BY collection_id`; jumlah "termasuk subfolder" dihitung di Rust dari peta
    /// induk yang sudah dimuat sekali. Galat dikembalikan apa adanya agar UI dapat membedakan
    /// "pustaka kosong" dari "basis data rusak" (audit `A-P2-13`).
    pub fn sidebar_counts(&self) -> Result<crate::helpers::SidebarCounts, StorageError> {
        use crate::helpers::{SidebarCounts, collect_descendant_ids, load_all_collections_map};

        let active_total: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM \"references\" WHERE is_trashed = 0",
            [],
            |r| r.get(0),
        )?;
        let trash: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM \"references\" WHERE is_trashed = 1",
            [],
            |r| r.get(0),
        )?;
        let unfiled: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM \"references\" r WHERE r.is_trashed = 0 AND NOT EXISTS (SELECT 1 FROM reference_collections rc WHERE rc.reference_id = r.id)",
            [],
            |r| r.get(0),
        )?;

        let mut per_collection: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT rc.collection_id, COUNT(DISTINCT rc.reference_id) FROM reference_collections rc JOIN \"references\" r ON r.id = rc.reference_id WHERE r.is_trashed = 0 GROUP BY rc.collection_id",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (cid, n) = row?;
                per_collection.insert(cid, n.max(0) as usize);
            }
        }

        let pairs = load_all_collections_map(&self.conn)?;
        let mut recursive: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        for (cid, _) in &pairs {
            let total: usize = collect_descendant_ids(&pairs, cid)
                .iter()
                .filter_map(|d| per_collection.get(d).copied())
                .sum();
            recursive.insert(cid.clone(), total);
        }

        Ok(SidebarCounts {
            active_total: active_total.max(0) as usize,
            unfiled: unfiled.max(0) as usize,
            trash: trash.max(0) as usize,
            per_collection,
            recursive,
        })
    }

    // -------------------------------------------------------------------
    // Koleksi (folders & nested sub-folders, many-to-many, non-destruktif!)
    // -------------------------------------------------------------------

    pub fn create_collection(
        &self,
        name: &str,
        parent_id: Option<&str>,
    ) -> Result<Collection, StorageError> {
        let clean_name = name.trim();
        let col = Collection {
            id: sitasirs_core_model::generate_id(),
            parent_id: parent_id.map(str::to_string),
            name: if clean_name.is_empty() {
                "Koleksi Baru".to_string()
            } else {
                clean_name.to_string()
            },
            sort_order: 0,
            created_at: now_iso8601(),
        };
        if let Some(pid) = &col.parent_id {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM collections WHERE id = ?1)",
                params![pid],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(StorageError::CollectionNotFound(pid.clone()));
            }
        }
        self.conn.execute(
            "INSERT INTO collections (id, parent_id, name, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![col.id, col.parent_id, col.name, col.sort_order, col.created_at],
        )?;
        Ok(col)
    }

    pub fn list_collections(&self) -> Result<Vec<Collection>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, parent_id, name, sort_order, created_at FROM collections ORDER BY sort_order ASC, name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Collection {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                name: row.get(2)?,
                sort_order: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn rename_collection(&self, id: &str, new_name: &str) -> Result<(), StorageError> {
        let changed = self.conn.execute(
            "UPDATE collections SET name = ?1 WHERE id = ?2",
            params![new_name.trim(), id],
        )?;
        if changed == 0 {
            return Err(StorageError::CollectionNotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn move_collection(
        &self,
        id: &str,
        new_parent_id: Option<&str>,
    ) -> Result<(), StorageError> {
        if new_parent_id == Some(id) {
            return Err(StorageError::CollectionCycle(
                "Folder tidak dapat dipindah ke dalam dirinya sendiri".to_string(),
            ));
        }
        if let Some(target) = new_parent_id {
            // Periksa apakah `target` adalah keturunan dari `id`.
            let pairs = load_all_collections_map(&self.conn)?;
            let descendants = collect_descendant_ids(&pairs, id);
            if descendants.iter().any(|d| d == target) {
                return Err(StorageError::CollectionCycle(
                    "Folder tujuan berada di dalam sub-folder folder yang dipindahkan".to_string(),
                ));
            }
        }
        self.conn.execute(
            "UPDATE collections SET parent_id = ?1 WHERE id = ?2",
            params![new_parent_id, id],
        )?;
        Ok(())
    }

    /// Menghapus folder virtual SAJA: anak folder di-reparent ke induk yang dihapus, relasi `reference_collections` folder ini dibersihkan.
    /// **Referensi dan file PDF tidak pernah dihapus oleh penghapusan folder!**
    pub fn delete_collection(&self, id: &str) -> Result<(), StorageError> {
        let parent: Option<String> = self
            .conn
            .query_row(
                "SELECT parent_id FROM collections WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE collections SET parent_id = ?1 WHERE parent_id = ?2",
            params![parent, id],
        )?;
        tx.execute(
            "DELETE FROM reference_collections WHERE collection_id = ?1",
            params![id],
        )?;
        tx.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
        tx.commit()?;
        Ok(())
    }

    /// Menautkan satu atau banyak referensi ke satu atau banyak folder tanpa menggandakan referensi maupun PDF.
    pub fn add_to_collections(
        &self,
        reference_ids: &[String],
        collection_ids: &[String],
    ) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        for rid in reference_ids {
            for cid in collection_ids {
                tx.execute(
                    "INSERT OR IGNORE INTO reference_collections (reference_id, collection_id) VALUES (?1, ?2)",
                    params![rid, cid],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Menghapus referensi dari folder hanya pada tabel `reference_collections` — item tetap ada di All References dan PDF tetap di disk.
    pub fn remove_from_collections(
        &self,
        reference_ids: &[String],
        collection_id: &str,
    ) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        for rid in reference_ids {
            tx.execute(
                "DELETE FROM reference_collections WHERE reference_id = ?1 AND collection_id = ?2",
                params![rid, collection_id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn reference_collection_ids(
        &self,
        reference_id: &str,
    ) -> Result<Vec<String>, StorageError> {
        load_collection_ids_for(&self.conn, reference_id)
    }

    pub fn set_reference_collections(
        &mut self,
        reference_id: &str,
        collection_ids: &[String],
    ) -> Result<(), StorageError> {
        self.record_undo("Pindah relasi koleksi", &[reference_id.to_string()])?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM reference_collections WHERE reference_id = ?1",
            params![reference_id],
        )?;
        for cid in collection_ids {
            tx.execute(
                "INSERT OR IGNORE INTO reference_collections (reference_id, collection_id) VALUES (?1, ?2)",
                params![reference_id, cid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    // -------------------------------------------------------------------
    // Tag & Smart Folders
    // -------------------------------------------------------------------

    pub fn set_reference_tags(
        &mut self,
        reference_id: &str,
        tags: &[String],
    ) -> Result<(), StorageError> {
        self.record_undo("Ubah tag", &[reference_id.to_string()])?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM reference_tags WHERE reference_id = ?1",
            params![reference_id],
        )?;
        for name in tags {
            let clean = name.trim();
            if clean.is_empty() {
                continue;
            }
            tx.execute(
                "INSERT OR IGNORE INTO tags (id, name, color_hex) VALUES (?1, ?2, '#5B6270')",
                params![sitasirs_core_model::generate_id(), clean],
            )?;
            let tid: String = tx.query_row(
                "SELECT id FROM tags WHERE name = ?1 COLLATE NOCASE",
                params![clean],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO reference_tags (reference_id, tag_id) VALUES (?1, ?2)",
                params![reference_id, tid],
            )?;
        }
        tx_refresh_fts(&tx, reference_id)?;
        tx.commit()?;
        Ok(())
    }

    /// Daftar `(nama_tag, warna_hex, jumlah_item_tidak_di_trash)`.
    pub fn list_tags(&self) -> Result<Vec<(String, String, i64)>, StorageError> {
        let mut stmt = self.conn.prepare(
            r#"SELECT t.name, t.color_hex,
                    (SELECT COUNT(*) FROM reference_tags rt JOIN "references" r ON r.id = rt.reference_id
                     WHERE rt.tag_id = t.id AND r.is_trashed = 0)
                FROM tags t ORDER BY t.name COLLATE NOCASE"#,
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn set_tag_color(&self, name: &str, color_hex: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "UPDATE tags SET color_hex = ?1 WHERE name = ?2 COLLATE NOCASE",
            params![color_hex, name],
        )?;
        Ok(())
    }

    pub fn list_by_tag(&self, tag_name: &str) -> Result<Vec<Reference>, StorageError> {
        let sql = format!(
            "SELECT {REF_COLS} FROM \"references\" r \
             WHERE r.is_trashed = 0 AND r.id IN (SELECT rt.reference_id FROM reference_tags rt JOIN tags t ON t.id = rt.tag_id WHERE t.name = ?1 COLLATE NOCASE) \
             ORDER BY r.created_at DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![tag_name.trim()], read_reference_row)?;
        let mut refs = rows.collect::<Result<Vec<_>, _>>()?;
        hydrate_references(&self.conn, &mut refs)?;
        Ok(refs)
    }

    pub fn list_smart_folders(&self) -> Result<Vec<SmartFolder>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, filter_json, sort_order FROM smart_folders ORDER BY sort_order ASC, rowid ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SmartFolder {
                id: row.get(0)?,
                name: row.get(1)?,
                filter_json: row.get(2)?,
                sort_order: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn create_smart_folder(
        &self,
        name: &str,
        filter: &SmartFilter,
    ) -> Result<SmartFolder, StorageError> {
        let filter_json =
            serde_json::to_string(filter).map_err(|e| StorageError::BackupFormat {
                reason: e.to_string(),
            })?;
        let sf = SmartFolder {
            id: sitasirs_core_model::generate_id(),
            name: name.trim().to_string(),
            filter_json,
            sort_order: 100,
        };
        self.conn.execute(
            "INSERT INTO smart_folders (id, name, filter_json, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![sf.id, sf.name, sf.filter_json, sf.sort_order],
        )?;
        Ok(sf)
    }

    pub fn delete_smart_folder(&self, id: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "DELETE FROM smart_folders WHERE id = ?1 AND id NOT LIKE 'builtin-%'",
            params![id],
        )?;
        Ok(())
    }

    /// Mengevaluasi Smart Folder (`filter_json`) terhadap seluruh referensi aktif.
    pub fn evaluate_smart_folder(
        &self,
        folder: &SmartFolder,
    ) -> Result<Vec<Reference>, StorageError> {
        let filter: SmartFilter =
            serde_json::from_str(&folder.filter_json).map_err(|e| StorageError::BackupFormat {
                reason: format!(
                    "filter_json tidak sah untuk smart folder '{}': {e}",
                    folder.name
                ),
            })?;
        self.evaluate_smart_filter(&filter)
    }

    /// Mengevaluasi Smart Folder langsung di SQL, lalu menjalankan `matches` sebagai penjaga
    /// terakhir (audit `A-P2-06`).
    ///
    /// Sebelumnya setiap filter memuat **seluruh** tabel `references` (plus himpunan lampiran
    /// global) lalu menyaring di Rust; pada 10.000 item itu berarti ribuan baris dibaca untuk
    /// filter yang seharusnya hanya menyentuh belasan. Sekarang bagian yang dapat dinyatakan di
    /// SQL menjadi prafilter, sementara `SmartFilter::matches` tetap dijalankan agar kasus tepi
    /// berperilaku identik dengan versi lama.
    pub fn evaluate_smart_filter(
        &self,
        filter: &SmartFilter,
    ) -> Result<Vec<Reference>, StorageError> {
        let now_year = current_utc_year();
        let (where_sql, args) = smart_filter_sql(filter, now_year);
        let sql = format!(
            "SELECT {REF_COLS} FROM \"references\" r WHERE r.is_trashed = 0{where_sql} ORDER BY r.created_at DESC, r.rowid ASC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let mut refs: Vec<Reference> = stmt
            .query_map(rusqlite::params_from_iter(args.iter()), read_reference_row)?
            .collect::<Result<Vec<_>, _>>()?;
        hydrate_references(&self.conn, &mut refs)?;

        let ids: Vec<String> = refs.iter().map(|r| r.id.clone()).collect();
        let has_pdf_set = attachment_ids_for(&self.conn, &ids)?;
        let dup_ids = if matches!(filter, SmartFilter::Duplicates) {
            duplicate_reference_ids(&refs)
        } else {
            HashSet::new()
        };
        refs.retain(|r| {
            if matches!(filter, SmartFilter::Duplicates) {
                return dup_ids.contains(&r.id);
            }
            if matches!(filter, SmartFilter::Collection { .. }) {
                // Sudah disaring tepat oleh SQL (klausa IN pada reference_collections).
                return true;
            }
            let ctx = FilterContext {
                has_pdf: has_pdf_set.contains(&r.id),
                now_year,
                reference_ids_in_collection: &[],
            };
            filter.matches(r, &ctx)
        });
        Ok(refs)
    }

    // -------------------------------------------------------------------
    // Status Baca, Trash, Retraksi
    // -------------------------------------------------------------------

    pub fn set_reading_status(
        &mut self,
        reference_id: &str,
        status: ReadingStatus,
    ) -> Result<(), StorageError> {
        self.record_undo("Ubah status baca", &[reference_id.to_string()])?;
        self.conn.execute(
            "UPDATE \"references\" SET reading_status = ?1, updated_at = ?2 WHERE id = ?3",
            params![status.as_str(), now_iso8601(), reference_id],
        )?;
        Ok(())
    }

    pub fn set_retraction_status(
        &mut self,
        reference_id: &str,
        status: RetractionStatus,
        note: &str,
    ) -> Result<(), StorageError> {
        self.record_undo("Perbarui status retraksi", &[reference_id.to_string()])?;
        self.conn.execute(
            "UPDATE \"references\" SET retraction_status = ?1, retraction_note = ?2, updated_at = ?3 WHERE id = ?4",
            params![status.as_str(), note, now_iso8601(), reference_id],
        )?;
        Ok(())
    }

    /// Menandai banyak referensi sebagai `status` dalam **satu transaksi** dan **satu** entri undo
    /// (audit `A-P2-15`, melengkapi `U-P1-03`).
    ///
    /// Versi lama memanggil `save_reference` per item sehingga ratusan transaksi dan ratusan
    /// entri undo terbentuk untuk satu klik "terima semua"; membatalkannya butuh ratusan undo.
    /// Mengembalikan jumlah baris yang benar-benar berubah.
    pub fn set_verification_status_bulk(
        &mut self,
        ids: &[String],
        status: VerificationStatus,
    ) -> Result<usize, StorageError> {
        let mut unique: Vec<String> = Vec::new();
        for id in ids {
            if !unique.iter().any(|x| x == id) {
                unique.push(id.clone());
            }
        }
        if unique.is_empty() {
            return Ok(0);
        }
        self.record_undo("Terima verifikasi massal", &unique)?;
        let tx = self.conn.unchecked_transaction()?;
        let mut changed = 0_usize;
        {
            let mut stmt = tx.prepare(
                "UPDATE \"references\" SET verification_status = ?1, updated_at = ?2 WHERE id = ?3 AND verification_status <> ?1",
            )?;
            for id in &unique {
                changed += stmt.execute(params![status.as_str(), now_iso8601(), id])?;
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    pub fn trash_reference(&mut self, reference_id: &str) -> Result<(), StorageError> {
        self.record_undo("Pindahkan ke Trash", &[reference_id.to_string()])?;
        self.conn.execute(
            "UPDATE \"references\" SET is_trashed = 1, trashed_at = ?1 WHERE id = ?2",
            params![now_iso8601(), reference_id],
        )?;
        Ok(())
    }

    pub fn restore_from_trash(&mut self, reference_id: &str) -> Result<(), StorageError> {
        self.record_undo("Pulihkan dari Trash", &[reference_id.to_string()])?;
        self.conn.execute(
            "UPDATE \"references\" SET is_trashed = 0, trashed_at = NULL WHERE id = ?1",
            params![reference_id],
        )?;
        Ok(())
    }

    /// *Empty Trash* — satu-satunya jalur yang menghapus referensi dan file PDF yang tidak lagi dirujuk referensi lain!
    ///
    /// Perubahan basis data dijalankan dalam **satu transaksi** sehingga tidak pernah terjadi keadaan
    /// campuran (sebagian baris terhapus). Berkas fisik baru dihapus *setelah* commit, dan kegagalan
    /// penghapusan berkas tidak membatalkan hasil DB (audit A-P0-02).
    pub fn empty_trash(&mut self) -> Result<usize, StorageError> {
        let tx = self.conn.transaction()?;
        let candidates: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT a.relative_path FROM attachments a JOIN \"references\" r ON r.id = a.reference_id WHERE r.is_trashed = 1",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM \"references\" WHERE is_trashed = 1",
            [],
            |r| r.get(0),
        )?;
        tx.execute("DELETE FROM \"references\" WHERE is_trashed = 1", [])?;
        tx.execute(
            "DELETE FROM references_fts WHERE reference_id NOT IN (SELECT id FROM \"references\")",
            [],
        )?;
        tx.commit()?;

        // Hapus file PDF fisik hanya jika sudah tidak dirujuk baris attachment lain mana pun di database.
        for rel in candidates {
            let still_used = self.attachment_path_still_referenced(&rel)?;
            if still_used {
                continue;
            }
            if let Ok(clean_rel) = normalize_relative_pdf_path(&rel) {
                let full = self.data_root.join(clean_rel);
                if full.starts_with(&self.data_root) {
                    let _ = fs::remove_file(&full);
                }
            }
        }
        Ok(usize::try_from(count).unwrap_or(0))
    }

    fn attachment_path_still_referenced(&self, rel: &str) -> Result<bool, StorageError> {
        let still_used: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM attachments WHERE relative_path = ?1)",
            params![rel],
            |r| r.get(0),
        )?;
        Ok(still_used)
    }

    /// Memindahkan **banyak** referensi ke Sampah dengan **satu** entri undo.
    ///
    /// Ini memperbaiki perilaku lama yang mencatat satu entri undo per item sehingga satu
    /// `Ctrl+Z` hanya memulihkan satu referensi dari operasi massal (audit U-P1-03).
    pub fn trash_references(&mut self, ids: &[String]) -> Result<usize, StorageError> {
        if ids.is_empty() {
            return Ok(0);
        }
        self.record_undo("Pindahkan ke Trash", ids)?;
        let now = now_iso8601();
        let tx = self.conn.transaction()?;
        let mut moved = 0_usize;
        {
            let mut stmt = tx.prepare(
                "UPDATE \"references\" SET is_trashed = 1, trashed_at = ?1 WHERE id = ?2 AND is_trashed = 0",
            )?;
            for id in ids {
                moved += stmt.execute(params![now, id])?;
            }
        }
        tx.commit()?;
        Ok(moved)
    }

    /// Memulihkan **banyak** referensi dari Sampah dengan **satu** entri undo.
    pub fn restore_references(&mut self, ids: &[String]) -> Result<usize, StorageError> {
        if ids.is_empty() {
            return Ok(0);
        }
        self.record_undo("Pulihkan dari Trash", ids)?;
        let tx = self.conn.transaction()?;
        let mut restored = 0_usize;
        {
            let mut stmt = tx.prepare(
                "UPDATE \"references\" SET is_trashed = 0, trashed_at = NULL WHERE id = ?1 AND is_trashed = 1",
            )?;
            for id in ids {
                restored += stmt.execute(params![id])?;
            }
        }
        tx.commit()?;
        Ok(restored)
    }

    // -------------------------------------------------------------------
    // Catatan (notes ter-link halaman, ikut terindeks FTS5)
    // -------------------------------------------------------------------

    pub fn add_note(&self, note: &Note) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO notes (id, reference_id, page_number, quoted_text, content_md, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![note.id, note.reference_id, note.page_number.map(i64::from), note.quoted_text.as_deref().unwrap_or(""), note.content_md, note.color, note.created_at, note.updated_at],
        )?;
        let tx = self.conn.unchecked_transaction()?;
        tx_refresh_fts(&tx, &note.reference_id)?;
        tx.commit()?;
        Ok(())
    }

    pub fn update_note(&self, note: &Note) -> Result<(), StorageError> {
        self.conn.execute(
            "UPDATE notes SET page_number = ?1, quoted_text = ?2, content_md = ?3, color = ?4, updated_at = ?5 WHERE id = ?6",
            params![note.page_number.map(i64::from), note.quoted_text.as_deref().unwrap_or(""), note.content_md, note.color, note.updated_at, note.id],
        )?;
        let tx = self.conn.unchecked_transaction()?;
        tx_refresh_fts(&tx, &note.reference_id)?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_note(&self, note_id: &str) -> Result<(), StorageError> {
        let ref_id: Option<String> = self
            .conn
            .query_row(
                "SELECT reference_id FROM notes WHERE id = ?1",
                params![note_id],
                |r| r.get(0),
            )
            .optional()?;
        self.conn
            .execute("DELETE FROM notes WHERE id = ?1", params![note_id])?;
        if let Some(rid) = ref_id {
            let tx = self.conn.unchecked_transaction()?;
            tx_refresh_fts(&tx, &rid)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn notes_for(&self, reference_id: &str) -> Result<Vec<Note>, StorageError> {
        notes_for_ref_conn(&self.conn, reference_id)
    }

    // -------------------------------------------------------------------
    // Deteksi duplikat & backup pendukung
    // -------------------------------------------------------------------

    /// Menemukan pasangan kemungkinan duplikat (DOI sama atau judul yang sangat mirip + tahun sama).
    pub fn find_duplicate_pairs(&self) -> Result<Vec<DuplicatePair>, StorageError> {
        let refs = self.list_references(ListScope::All)?;
        let mut out = Vec::new();
        let mut seen_pairs: HashSet<(String, String)> = HashSet::new();
        // Kelompokkan kandidat berdasarkan kunci longgar (DOI atau potongan awal judul + tahun) agar O(N), tidak O(N²) untuk 10.000 item.
        let mut buckets: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, r) in refs.iter().enumerate() {
            let d = r.doi.trim().to_ascii_lowercase();
            if !d.is_empty() {
                buckets.entry(format!("doi:{d}")).or_default().push(idx);
            }
            let title_fold = fold_title_key(&r.title);
            if title_fold.chars().count() >= 8 {
                buckets
                    .entry(format!("t:{title_fold}"))
                    .or_default()
                    .push(idx);
            }
        }
        for indices in buckets.values() {
            if indices.len() < 2 || indices.len() > 200 {
                continue;
            }
            for i_pos in 0..indices.len() {
                for j_pos in (i_pos + 1)..indices.len() {
                    let a = &refs[indices[i_pos]];
                    let b = &refs[indices[j_pos]];
                    let key = if a.id < b.id {
                        (a.id.clone(), b.id.clone())
                    } else {
                        (b.id.clone(), a.id.clone())
                    };
                    if seen_pairs.contains(&key) {
                        continue;
                    }
                    let mut reason = None;
                    if !a.doi.is_empty() && a.doi.eq_ignore_ascii_case(&b.doi) {
                        reason = Some("DOI identik".to_string());
                    } else {
                        let ta = a.title.trim().to_lowercase();
                        let tb = b.title.trim().to_lowercase();
                        let sim = sitasirs_id_norm::title_similarity(&ta, &tb);
                        if sim >= 0.90 {
                            reason = Some(format!("Kemiripan judul {:.0}%", sim * 100.0));
                        }
                    }
                    if let Some(rsn) = reason {
                        seen_pairs.insert(key);
                        out.push(DuplicatePair {
                            a: a.clone(),
                            b: b.clone(),
                            reason: rsn,
                        });
                    }
                }
            }
            if out.len() >= 2_000 {
                break;
            }
        }
        Ok(out)
    }

    /// Penggabungan duplikat non-destruktif: metadata digabung ke referensi `keep_id`, seluruh tag, penulis, lampiran, catatan, dan relasi koleksi dari `merge_id` dipindahkan ke `keep_id`, lalu item `merge_id` dipindahkan ke Trash (bukan dihapus permanen!).
    pub fn merge_references(&mut self, keep_id: &str, merge_id: &str) -> Result<(), StorageError> {
        if keep_id == merge_id {
            return Ok(());
        }
        self.record_undo(
            "Gabungkan duplikat",
            &[keep_id.to_string(), merge_id.to_string()],
        )?;
        let preferred = self
            .get_reference(keep_id)?
            .ok_or_else(|| StorageError::ReferenceNotFound(keep_id.to_string()))?;
        let other = self
            .get_reference(merge_id)?
            .ok_or_else(|| StorageError::ReferenceNotFound(merge_id.to_string()))?;
        let mut merged = Reference::non_destructive_merge(&preferred, &other);
        merged.id = keep_id.to_string();

        let tx = self.conn.transaction()?;
        // Pindahkan record attachment saja (file PDF di disk tidak dipindah/digandakan, relative_path tetap valid!),
        // dan cegah konflik UNIQUE(reference_id, relative_path) bila keduanya kebetulan menunjuk file relatif yang sama.
        tx.execute(
            "DELETE FROM attachments WHERE reference_id = ?1 AND relative_path IN (SELECT relative_path FROM attachments WHERE reference_id = ?2)",
            params![keep_id, merge_id],
        )?;
        tx.execute(
            "UPDATE attachments SET reference_id = ?1 WHERE reference_id = ?2",
            params![keep_id, merge_id],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO reference_collections (reference_id, collection_id) SELECT ?1, collection_id FROM reference_collections WHERE reference_id = ?2",
            params![keep_id, merge_id],
        )?;
        tx.execute(
            "UPDATE notes SET reference_id = ?1 WHERE reference_id = ?2",
            params![keep_id, merge_id],
        )?;
        tx_write_reference(&tx, &merged, None)?;
        tx.execute(
            "UPDATE \"references\" SET is_trashed = 1, trashed_at = ?1 WHERE id = ?2",
            params![now_iso8601(), merge_id],
        )?;
        tx_refresh_fts(&tx, merge_id)?;
        // Metadata `keep_id` berubah karena penggabungan: indeks FTS-nya juga harus disegarkan
        // agar pencarian tidak menunjuk judul/abstrak lama (audit A-P2-08).
        tx_refresh_fts(&tx, keep_id)?;
        tx.commit()?;
        Ok(())
    }

    /// Menghapus semua entri indeks pencarian dan menyusun ulang dari isi tabel (berguna setelah migrasi/impor besar).
    pub fn rebuild_search_index(&self) -> Result<(), StorageError> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM references_fts", [])?;
        let ids: Vec<String> = {
            let mut stmt = tx.prepare("SELECT id FROM \"references\"")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for id in ids {
            tx_refresh_fts(&tx, &id)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn load_all_notes(&self) -> Result<Vec<Note>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, reference_id, page_number, quoted_text, content_md, color, created_at, updated_at FROM notes",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                reference_id: row.get(1)?,
                page_number: row.get::<_, Option<i64>>(2)?.map(|p| p as u32),
                quoted_text: {
                    let s: String = row.get(3)?;
                    if s.is_empty() { None } else { Some(s) }
                },
                content_md: row.get(4)?,
                color: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}

/// Menerjemahkan `SmartFilter` menjadi klausa `WHERE` tambahan beserta argumennya
/// (audit `A-P2-06`).
///
/// Klausa yang dihasilkan **selalu superset** dari hasil Rust: untuk filter berbasis tanggal
/// (`AddedLastDays`) dipakai kelonggaran satu hari agar batas jam tidak memotong baris yang
/// seharusnya lolos; sisa penyaringan tetap dilakukan oleh `SmartFilter::matches`.
fn smart_filter_sql(filter: &SmartFilter, now_year: i32) -> (String, Vec<rusqlite::types::Value>) {
    use rusqlite::types::Value;
    let mut sql = String::new();
    let mut args: Vec<Value> = Vec::new();
    match filter {
        SmartFilter::WithoutPdf => sql
            .push_str(" AND NOT EXISTS (SELECT 1 FROM attachments a WHERE a.reference_id = r.id)"),
        SmartFilter::NeedsVerification => {
            sql.push_str(" AND r.verification_status <> ?");
            args.push(Value::Text(
                VerificationStatus::Verified.as_str().to_string(),
            ));
        }
        SmartFilter::RetractionAlert => {
            sql.push_str(" AND r.retraction_status <> 'none'");
        }
        // Duplikat ditandai lewat kolom `extra` (JSON); disaring penuh di Rust.
        SmartFilter::Duplicates => {}
        SmartFilter::RecentYears { years } => {
            let min_year = now_year - i32::try_from(*years).unwrap_or(5) + 1;
            sql.push_str(" AND r.year IS NOT NULL AND r.year >= ?");
            args.push(Value::Integer(i64::from(min_year)));
        }
        SmartFilter::Unread => {
            sql.push_str(" AND r.reading_status = ?");
            args.push(Value::Text(ReadingStatus::Unread.as_str().to_string()));
        }
        SmartFilter::AddedLastDays { days } => {
            let kelonggaran = i64::from(*days) + 1;
            let cutoff = sitasirs_core_model::iso8601_from_unix_seconds(
                sitasirs_core_model::unix_seconds_now() - kelonggaran * 86_400,
            );
            sql.push_str(" AND r.created_at >= ?");
            args.push(Value::Text(cutoff));
        }
        SmartFilter::ReadingStatus { status } => {
            sql.push_str(" AND r.reading_status = ?");
            args.push(Value::Text(status.as_str().to_string()));
        }
        SmartFilter::Collection { collection_id } => {
            sql.push_str(
                " AND r.id IN (SELECT reference_id FROM reference_collections WHERE collection_id = ?)",
            );
            args.push(Value::Text(collection_id.clone()));
        }
        SmartFilter::Custom {
            year_min,
            year_max,
            has_pdf,
            required_tags,
            title_contains,
        } => {
            if let Some(min_y) = year_min {
                sql.push_str(" AND r.year IS NOT NULL AND r.year >= ?");
                args.push(Value::Integer(i64::from(*min_y)));
            }
            if let Some(max_y) = year_max {
                sql.push_str(" AND r.year IS NOT NULL AND r.year <= ?");
                args.push(Value::Integer(i64::from(*max_y)));
            }
            if let Some(butuh_pdf) = has_pdf {
                if *butuh_pdf {
                    sql.push_str(
                        " AND EXISTS (SELECT 1 FROM attachments a WHERE a.reference_id = r.id)",
                    );
                } else {
                    sql.push_str(
                        " AND NOT EXISTS (SELECT 1 FROM attachments a WHERE a.reference_id = r.id)",
                    );
                }
            }
            for tag in required_tags {
                sql.push_str(
                    " AND EXISTS (SELECT 1 FROM reference_tags rt JOIN tags t ON t.id = rt.tag_id WHERE rt.reference_id = r.id AND lower(t.name) = lower(?))",
                );
                args.push(Value::Text(tag.clone()));
            }
            if !title_contains.is_empty() {
                sql.push_str(" AND lower(r.title) LIKE ?");
                args.push(Value::Text(format!("%{}%", title_contains.to_lowercase())));
            }
        }
    }
    (sql, args)
}

/// Himpunan id referensi yang punya lampiran, dibatasi pada `ids` (audit `A-P2-02`/`A-P2-06`).
fn attachment_ids_for(conn: &Connection, ids: &[String]) -> Result<HashSet<String>, StorageError> {
    let mut out = HashSet::new();
    for chunk in ids.chunks(400) {
        let placeholders: Vec<String> = (1..=chunk.len()).map(|i| format!("?{i}")).collect();
        let sql = format!(
            "SELECT DISTINCT reference_id FROM attachments WHERE reference_id IN ({})",
            placeholders.join(", ")
        );
        let mut stmt = conn.prepare(&sql)?;
        let params_vec: Vec<&dyn rusqlite::types::ToSql> = chunk
            .iter()
            .map(|s| s as &dyn rusqlite::types::ToSql)
            .collect();
        let rows = stmt.query_map(params_vec.as_slice(), |r| r.get::<_, String>(0))?;
        for id in rows {
            out.insert(id?);
        }
    }
    Ok(out)
}

fn seed_builtin_smart_folders(conn: &Connection) -> Result<(), StorageError> {
    for sf in builtin_smart_folders() {
        conn.execute(
            "INSERT OR IGNORE INTO smart_folders (id, name, filter_json, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![sf.id, sf.name, sf.filter_json, sf.sort_order],
        )?;
    }
    // Beri nama deskriptif untuk Smart Folder kemungkinan duplikat bawaan (di-evaluasi lewat compute_extra_is_duplicate).
    Ok(())
}

impl Drop for LibraryDb {
    fn drop(&mut self) {
        // Ketika aplikasi ditutup, pastikan file `.sqlite-wal` di-checkpoint (`TRUNCATE`) agar folder portabel aman dipindah!
        let _ = self.conn.busy_timeout(Duration::from_millis(300));
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
}

fn fold_title_key(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().take(5).collect();
    words.join(" ")
}

/// Menelusuri folder PDF secara rekursif dan mengumpulkan berkas yang tidak terdaftar di `attachments`.
fn collect_orphan_files(dir: &Path, root: &Path, known: &HashSet<String>, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_orphan_files(&path, root, known, out);
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if !known.contains(&rel_str) {
            out.push(path);
        }
    }
}
