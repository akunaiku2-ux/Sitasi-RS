//! Backup dan restore perpustakaan ke/dari berkas JSON (`MASTER_PROMPT.md` §9 Phase 1).

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sitasirs_core_model::{
    Attachment, Collection, Note, Reference, SmartFolder, atomic_write_text, now_iso8601,
};

use crate::helpers::{
    REF_COLS, hydrate_references, read_reference_row, tx_refresh_fts, tx_write_reference,
};
use crate::{LibraryDb, StorageError};

const BACKUP_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct BackupEnvelope {
    version: u32,
    app: String,
    exported_at: String,
    collections: Vec<Collection>,
    references: Vec<Reference>,
    #[serde(default)]
    reference_collections: Vec<(String, String)>,
    #[serde(default)]
    attachments: Vec<Attachment>,
    #[serde(default)]
    notes: Vec<Note>,
    #[serde(default)]
    smart_folders: Vec<SmartFolder>,
}

impl LibraryDb {
    /// Mengembalikan string JSON lengkap seluruh perpustakaan (koleksi, penulis, tag, lampiran relatif, catatan, smart folder).
    pub fn export_backup_json(&self) -> Result<String, StorageError> {
        let mut refs_all = self.list_all_including_trashed()?;
        for r in &mut refs_all {
            r.tags = crate::helpers::load_tags_for(&self.conn, &r.id)?;
        }
        let rc_links = {
            let mut stmt = self
                .conn
                .prepare("SELECT reference_id, collection_id FROM reference_collections")?;
            let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let envelope = BackupEnvelope {
            version: BACKUP_SCHEMA_VERSION,
            app: format!("SitasiRS {}", env!("CARGO_PKG_VERSION")),
            exported_at: now_iso8601(),
            collections: self.list_collections()?,
            references: refs_all,
            reference_collections: rc_links,
            attachments: self.all_attachments()?,
            notes: self.load_all_notes()?,
            smart_folders: self.list_smart_folders()?,
        };
        serde_json::to_string_pretty(&envelope).map_err(|e| StorageError::BackupFormat {
            reason: e.to_string(),
        })
    }

    /// Menulis backup JSON ke file tujuan secara atomik (`.tmp` → flush/sync → `rename`).
    pub fn write_backup_to_file(&self, dest: &std::path::Path) -> Result<(), StorageError> {
        let text = self.export_backup_json()?;
        atomic_write_text(dest, &text)?;
        Ok(())
    }

    /// Memulihkan isi backup JSON ke perpustakaan.
    /// Bila `replace_existing = true`, seluruh isi lama digantikan persis; bila `false`, digabung dengan id baru agar tidak menimpa.
    pub fn import_backup_json(
        &mut self,
        text: &str,
        replace_existing: bool,
    ) -> Result<usize, StorageError> {
        let env: BackupEnvelope =
            serde_json::from_str(text).map_err(|e| StorageError::BackupFormat {
                reason: e.to_string(),
            })?;
        if env.version != BACKUP_SCHEMA_VERSION {
            return Err(StorageError::BackupFormat {
                reason: format!(
                    "Versi backup {} tidak didukung (versi didukung: {}).",
                    env.version, BACKUP_SCHEMA_VERSION
                ),
            });
        }

        let count = env.references.len();
        let tx = self.conn.transaction()?;
        if replace_existing {
            tx.execute("DELETE FROM \"references\"", [])?;
            tx.execute("DELETE FROM collections", [])?;
            tx.execute("DELETE FROM tags", [])?;
            tx.execute("DELETE FROM smart_folders", [])?;
            tx.execute("DELETE FROM references_fts", [])?;
        }

        let mut mapped_col_ids = std::collections::HashMap::new();
        let mut next_sort = 100_i64;
        for c in &env.collections {
            let mut id = c.id.clone();
            if !replace_existing {
                let exists: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM collections WHERE id = ?1)",
                    params![id],
                    |r| r.get(0),
                )?;
                if exists {
                    id = sitasirs_core_model::generate_id();
                }
            }
            tx.execute(
                "INSERT INTO collections (id, parent_id, name, sort_order, created_at) VALUES (?1, NULL, ?2, ?3, ?4)",
                params![id, c.name, c.sort_order, c.created_at],
            )?;
            mapped_col_ids.insert(c.id.clone(), id);
            next_sort += 1;
        }
        let _ = next_sort;
        for c in &env.collections {
            if let Some(new_parent) = c.parent_id.as_ref().and_then(|p| mapped_col_ids.get(p))
                && let Some(my_id) = mapped_col_ids.get(&c.id)
            {
                tx.execute(
                    "UPDATE collections SET parent_id = ?1 WHERE id = ?2",
                    params![new_parent, my_id],
                )?;
            }
        }

        // Kelompokkan relasi koleksi per reference_id asli.
        let mut cols_by_ref: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for (rid, cid) in &env.reference_collections {
            cols_by_ref
                .entry(rid.clone())
                .or_default()
                .push(cid.clone());
        }

        let mut ref_id_map: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        let mut citekey_set = std::collections::HashSet::new();
        if !replace_existing {
            // Mode gabung harus memperhitungkan citekey yang **sudah ada** di pustaka, bukan hanya
            // yang dihasilkan selama impor ini; tanpa itu impor gagal dengan UNIQUE constraint
            // (audit A-P4-05).
            let mut stmt = tx.prepare("SELECT citekey FROM \"references\"")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for k in rows {
                citekey_set.insert(k?.to_ascii_lowercase());
            }
        }
        for r in &env.references {
            let mut item = r.clone();
            if !replace_existing {
                let new_id = sitasirs_core_model::generate_id();
                ref_id_map.insert(item.id.clone(), new_id.clone());
                item.id = new_id;
                item.citekey.clear();
            }
            if item.citekey.trim().is_empty() {
                item.citekey = sitasirs_id_norm::generate_citekey(
                    "{author}{year}{firstword}",
                    &item.first_author_family().into_iter().collect::<Vec<_>>(),
                    item.year,
                    &item.title,
                );
            }
            if replace_existing {
                let occupied: Option<String> = tx
                    .query_row(
                        "SELECT id FROM \"references\" WHERE citekey = ?1 AND id <> ?2",
                        params![item.citekey, item.id],
                        |x| x.get(0),
                    )
                    .optional()?;
                if occupied.is_some() {
                    crate::helpers::reserve_unique_citekey(&mut citekey_set, &mut item);
                } else {
                    citekey_set.insert(item.citekey.to_ascii_lowercase());
                }
            } else {
                crate::helpers::reserve_unique_citekey(&mut citekey_set, &mut item);
            }
            let mapped_cids: Vec<String> = cols_by_ref
                .get(&r.id)
                .map(|v| {
                    v.iter()
                        .filter_map(|cid| mapped_col_ids.get(cid).cloned())
                        .collect()
                })
                .unwrap_or_default();
            tx_write_reference(&tx, &item, Some(&mapped_cids))?;
            ref_id_map
                .entry(r.id.clone())
                .or_insert_with(|| item.id.clone());
        }

        for att in &env.attachments {
            let Ok(clean_rel) =
                sitasirs_core_model::normalize_relative_pdf_path(&att.relative_path)
            else {
                continue;
            };
            let target_rid = if replace_existing {
                att.reference_id.clone()
            } else {
                ref_id_map
                    .get(&att.reference_id)
                    .cloned()
                    .unwrap_or_default()
            };
            if target_rid.is_empty() {
                continue;
            }
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM \"references\" WHERE id = ?1)",
                params![target_rid],
                |r| r.get(0),
            )?;
            if !exists {
                continue;
            }
            let att_id = if replace_existing {
                att.id.clone()
            } else {
                sitasirs_core_model::generate_id()
            };
            tx.execute(
                r#"INSERT OR IGNORE INTO attachments (
                    id, reference_id, kind, relative_path, original_filename, sha256, file_size,
                    page_count, is_scanned, extracted_text_indexed, added_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"#,
                params![
                    att_id,
                    target_rid,
                    att.kind,
                    clean_rel,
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

        for n in &env.notes {
            let target_rid = if replace_existing {
                n.reference_id.clone()
            } else {
                ref_id_map.get(&n.reference_id).cloned().unwrap_or_default()
            };
            if target_rid.is_empty() {
                continue;
            }
            tx.execute(
                "INSERT OR IGNORE INTO notes (id, reference_id, page_number, quoted_text, content_md, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    if replace_existing { n.id.clone() } else { sitasirs_core_model::generate_id() },
                    target_rid,
                    n.page_number.map(i64::from),
                    n.quoted_text,
                    n.content_md,
                    n.color,
                    n.created_at,
                    n.updated_at
                ],
            )?;
        }

        for sf in &env.smart_folders {
            tx.execute(
                "INSERT OR IGNORE INTO smart_folders (id, name, filter_json, sort_order) VALUES (?1, ?2, ?3, ?4)",
                params![sf.id, sf.name, sf.filter_json, sf.sort_order],
            )?;
        }

        let ids: Vec<String> = {
            let mut stmt = tx.prepare("SELECT id FROM \"references\"")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for id in ids {
            tx_refresh_fts(&tx, &id)?;
        }
        tx.commit()?;
        Ok(count)
    }

    fn list_all_including_trashed(&self) -> Result<Vec<Reference>, StorageError> {
        let sql = format!("SELECT {REF_COLS} FROM \"references\" r ORDER BY r.created_at DESC");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], read_reference_row)?;
        let mut refs = rows.collect::<Result<Vec<_>, _>>()?;
        hydrate_references(&self.conn, &mut refs)?;
        Ok(refs)
    }
}
