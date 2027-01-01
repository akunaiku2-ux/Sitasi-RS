//! Helper internal SQL: pemetaan baris, sinkronisasi FTS5, penulis, tag, dan penegakan citekey unik.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params, params_from_iter};
use serde::{Deserialize, Serialize};
use sitasirs_core_model::{
    Attachment, Author, AuthorRole, ItemType, MetadataSource, Note, ReadingStatus, Reference,
    RetractionStatus, VerificationStatus, generate_id, now_iso8601,
};
use sitasirs_id_norm::generate_citekey;

use crate::StorageError;

/// Daftar kolom eksplisit (`SELECT`) yang harus sama urutannya dengan indeks di `read_reference_row`.
pub(crate) const REF_COLS: &str = r#"
r.id, r.citekey, r.item_type, r.title, COALESCE(r.short_title, ''), r.container_title,
r.publisher, r.publisher_place, r.volume, r.issue, r.pages, r.year, r.month, r.day,
r.edition, r.language, r.abstract_text, r.url, r.accessed_date, r.doi, r.isbn, r.issn,
r.eissn, r.pmid, r.arxiv_id, r.extra_json, r.verification_status, r.confidence_score,
r.verification_reason, r.metadata_source, r.reading_status, r.retraction_status,
r.retraction_note, r.is_trashed, r.trashed_at, r.created_at, r.updated_at
"#;

pub(crate) fn read_reference_row(row: &Row<'_>) -> rusqlite::Result<Reference> {
    let item_type_str: String = row.get(2)?;
    let verif_str: String = row.get(26)?;
    let source_str: String = row.get(29)?;
    let reading_str: String = row.get(30)?;
    let retr_str: String = row.get(31)?;
    let score_raw: i64 = row.get(27)?;
    Ok(Reference {
        id: row.get(0)?,      // 0 id
        citekey: row.get(1)?, // 1 citekey
        item_type: ItemType::from_str_opt(&item_type_str).unwrap_or(ItemType::Document), // 2 item_type
        title: row.get(3)?,                                                              // 3 title
        short_title: {
            // 4 short_title
            let s: String = row.get(4)?;
            if s.trim().is_empty() { None } else { Some(s) }
        },
        container_title: row.get(5)?, // 5 container_title
        publisher: row.get(6)?,       // 6 publisher
        publisher_place: row.get(7)?, // 7 publisher_place
        volume: row.get(8)?,          // 8 volume
        issue: row.get(9)?,           // 9 issue
        pages: row.get(10)?,          // 10 pages
        year: row.get(11)?,           // 11 year
        month: row.get::<_, Option<i64>>(12)?.map(|v| v as u32), // 12 month
        day: row.get::<_, Option<i64>>(13)?.map(|v| v as u32), // 13 day
        edition: row.get(14)?,        // 14 edition
        language: row.get(15)?,       // 15 language
        abstract_text: row.get(16)?,  // 16 abstract_text
        url: row.get(17)?,            // 17 url
        accessed_date: row.get(18)?,  // 18 accessed_date
        doi: row.get(19)?,            // 19 doi
        isbn: row.get(20)?,           // 20 isbn
        issn: row.get(21)?,           // 21 issn
        eissn: row.get(22)?,          // 22 eissn
        pmid: row.get(23)?,           // 23 pmid
        arxiv_id: row.get(24)?,       // 24 arxiv_id
        extra_json: row.get(25)?,     // 25 extra_json
        verification_status: VerificationStatus::from_str_opt(&verif_str).unwrap_or_default(), // 26
        confidence_score: score_raw.clamp(0, 100) as u8, // 27
        verification_reason: row.get(28)?, // 28 verification_reason
        metadata_source: MetadataSource::from_str_opt(&source_str).unwrap_or_default(), // 29
        reading_status: ReadingStatus::from_str_opt(&reading_str).unwrap_or_default(), // 30
        retraction_status: RetractionStatus::from_str_opt(&retr_str).unwrap_or_default(), // 31
        retraction_note: row.get(32)?, // 32 retraction_note
        is_trashed: row.get::<_, i64>(33)? != 0, // 33 is_trashed
        trashed_at: row.get(34)?,     // 34 trashed_at
        created_at: row.get(35)?,     // 35 created_at
        updated_at: row.get(36)?,     // 36 updated_at
        authors: Vec::new(),
        tags: Vec::new(),
    })
}

pub(crate) fn load_authors_for(
    conn: &Connection,
    reference_id: &str,
) -> Result<Vec<Author>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT family_name, given_name, suffix, literal_name, is_single_name, role FROM reference_authors WHERE reference_id = ?1 ORDER BY position ASC, rowid ASC",
    )?;
    let rows = stmt.query_map(params![reference_id], |row| {
        let lit: Option<String> = row.get(3)?;
        let single: i64 = row.get(4)?;
        let role_str: String = row.get(5)?;
        Ok(Author {
            family_name: row.get(0)?,
            given_name: row.get(1)?,
            suffix: row.get(2)?,
            literal_name: lit,
            is_single_name: single != 0,
            role: AuthorRole::from_str_opt(&role_str).unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub(crate) fn load_tags_for(
    conn: &Connection,
    reference_id: &str,
) -> Result<Vec<String>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT t.name FROM reference_tags rt JOIN tags t ON t.id = rt.tag_id WHERE rt.reference_id = ?1 ORDER BY t.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map(params![reference_id], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub(crate) fn load_reference_by_id(
    conn: &Connection,
    id: &str,
) -> Result<Option<Reference>, StorageError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {REF_COLS} FROM \"references\" r WHERE r.id = ?1"
    ))?;
    let found = stmt.query_row(params![id], read_reference_row).optional()?;
    match found {
        Some(mut r) => {
            r.authors = load_authors_for(conn, id)?;
            r.tags = load_tags_for(conn, id)?;
            Ok(Some(r))
        }
        None => Ok(None),
    }
}

/// Memuat seluruh penulis dan tag untuk kumpulan referensi hanya dengan dua query (tanpa N+1 query untuk 10.000 baris).
pub(crate) fn hydrate_references(
    conn: &Connection,
    refs: &mut [Reference],
) -> Result<(), StorageError> {
    if refs.is_empty() {
        return Ok(());
    }
    // Hanya baris milik referensi yang diminta, bukan seluruh tabel authors/tags
    // (audit A-P2-02). Dipecah per 400 id agar tetap di bawah batas parameter SQLite.
    let ids: Vec<String> = refs.iter().map(|r| r.id.clone()).collect();
    let mut authors_map: HashMap<String, Vec<Author>> = HashMap::with_capacity(refs.len());
    let mut tags_map: HashMap<String, Vec<String>> = HashMap::with_capacity(refs.len());
    for chunk in ids.chunks(400) {
        let placeholders = vec!["?"; chunk.len()].join(",");
        let authors_sql = format!(
            "SELECT reference_id, family_name, given_name, suffix, literal_name, is_single_name, role \
             FROM reference_authors WHERE reference_id IN ({placeholders}) \
             ORDER BY position ASC, rowid ASC"
        );
        {
            let mut stmt = conn.prepare(&authors_sql)?;
            let rows = stmt.query_map(params_from_iter(chunk.iter()), |row| {
                let lit: Option<String> = row.get(4)?;
                let single: i64 = row.get(5)?;
                let role_str: String = row.get(6)?;
                Ok((
                    row.get::<_, String>(0)?,
                    Author {
                        family_name: row.get(1)?,
                        given_name: row.get(2)?,
                        suffix: row.get(3)?,
                        literal_name: lit,
                        is_single_name: single != 0,
                        role: AuthorRole::from_str_opt(&role_str).unwrap_or_default(),
                    },
                ))
            })?;
            for r in rows {
                let (ref_id, author) = r?;
                authors_map.entry(ref_id).or_default().push(author);
            }
        }
        let tags_sql = format!(
            "SELECT rt.reference_id, t.name FROM reference_tags rt \
             JOIN tags t ON t.id = rt.tag_id WHERE rt.reference_id IN ({placeholders}) \
             ORDER BY t.name COLLATE NOCASE"
        );
        {
            let mut stmt = conn.prepare(&tags_sql)?;
            let rows = stmt.query_map(params_from_iter(chunk.iter()), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            for r in rows {
                let (ref_id, name) = r?;
                tags_map.entry(ref_id).or_default().push(name);
            }
        }
    }
    for r in refs.iter_mut() {
        if let Some(list) = authors_map.remove(&r.id) {
            // Pertahankan urutan posisi per role (query sudah terurut position).
            r.authors = list;
        }
        if let Some(tags) = tags_map.remove(&r.id) {
            r.tags = tags;
        }
    }
    Ok(())
}

/// Memastikan `reference.citekey` unik di seluruh tabel `references` (selain milik `reference.id` sendiri).
pub(crate) fn tx_write_reference(
    tx: &Transaction<'_>,
    reference: &Reference,
    replace_collections: Option<&[String]>,
) -> Result<(), StorageError> {
    let clean_doi = sitasirs_id_norm::normalize_doi(&reference.doi).unwrap_or_else(|| {
        reference
            .doi
            .trim()
            .trim_end_matches('.')
            .to_ascii_lowercase()
    });
    tx.execute(
        r#"INSERT INTO "references" (
            id, citekey, item_type, title, short_title, container_title, publisher, publisher_place,
            volume, issue, pages, year, month, day, edition, language, abstract_text, url, accessed_date,
            doi, isbn, issn, eissn, pmid, arxiv_id, extra_json, verification_status, confidence_score,
            verification_reason, metadata_source, reading_status, retraction_status, retraction_note,
            is_trashed, trashed_at, created_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
            ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37
        )
        ON CONFLICT(id) DO UPDATE SET
            citekey = excluded.citekey, item_type = excluded.item_type, title = excluded.title,
            short_title = excluded.short_title, container_title = excluded.container_title,
            publisher = excluded.publisher, publisher_place = excluded.publisher_place,
            volume = excluded.volume, issue = excluded.issue, pages = excluded.pages,
            year = excluded.year, month = excluded.month, day = excluded.day, edition = excluded.edition,
            language = excluded.language, abstract_text = excluded.abstract_text, url = excluded.url,
            accessed_date = excluded.accessed_date, doi = excluded.doi, isbn = excluded.isbn,
            issn = excluded.issn, eissn = excluded.eissn, pmid = excluded.pmid, arxiv_id = excluded.arxiv_id,
            extra_json = excluded.extra_json, verification_status = excluded.verification_status,
            confidence_score = excluded.confidence_score, verification_reason = excluded.verification_reason,
            metadata_source = excluded.metadata_source, reading_status = excluded.reading_status,
            retraction_status = excluded.retraction_status, retraction_note = excluded.retraction_note,
            is_trashed = excluded.is_trashed, trashed_at = excluded.trashed_at,
            created_at = excluded.created_at, updated_at = excluded.updated_at"#,
        params![
            reference.id,
            reference.citekey,
            reference.item_type.as_str(),
            reference.title,
            reference.short_title.clone().unwrap_or_default(),
            reference.container_title,
            reference.publisher,
            reference.publisher_place,
            reference.volume,
            reference.issue,
            reference.pages,
            reference.year,
            reference.month.map(i64::from),
            reference.day.map(i64::from),
            reference.edition,
            reference.language,
            reference.abstract_text,
            reference.url,
            reference.accessed_date,
            clean_doi,
            reference.isbn,
            reference.issn,
            reference.eissn,
            reference.pmid,
            reference.arxiv_id,
            reference.extra_json,
            reference.verification_status.as_str(),
            i64::from(reference.confidence_score),
            reference.verification_reason,
            reference.metadata_source.as_str(),
            reference.reading_status.as_str(),
            reference.retraction_status.as_str(),
            reference.retraction_note,
            i64::from(reference.is_trashed),
            reference.trashed_at,
            reference.created_at,
            reference.updated_at,
        ],
    )?;

    tx.execute(
        "DELETE FROM reference_authors WHERE reference_id = ?1",
        params![reference.id],
    )?;
    for (pos, author) in reference.authors.iter().enumerate() {
        tx.execute(
            r#"INSERT INTO reference_authors (
                id, reference_id, role, position, family_name, given_name, suffix, literal_name, is_single_name
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"#,
            params![
                generate_id(),
                reference.id,
                author.role.as_str(),
                i64::try_from(pos).unwrap_or(0),
                author.family_name,
                author.given_name,
                author.suffix,
                author.literal_name,
                i64::from(author.is_single_name || author.literal_name.is_some()),
            ],
        )?;
    }

    tx.execute(
        "DELETE FROM reference_tags WHERE reference_id = ?1",
        params![reference.id],
    )?;
    for tag_name in &reference.tags {
        let clean = tag_name.trim();
        if clean.is_empty() {
            continue;
        }
        tx.execute(
            "INSERT OR IGNORE INTO tags (id, name, color_hex) VALUES (?1, ?2, '#5B6270')",
            params![generate_id(), clean],
        )?;
        let tag_id: String = tx.query_row(
            "SELECT id FROM tags WHERE name = ?1 COLLATE NOCASE",
            params![clean],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO reference_tags (reference_id, tag_id) VALUES (?1, ?2)",
            params![reference.id, tag_id],
        )?;
    }

    if let Some(col_ids) = replace_collections {
        tx.execute(
            "DELETE FROM reference_collections WHERE reference_id = ?1",
            params![reference.id],
        )?;
        for cid in col_ids {
            tx.execute(
                "INSERT OR IGNORE INTO reference_collections (reference_id, collection_id) VALUES (?1, ?2)",
                params![reference.id, cid],
            )?;
        }
    }

    tx_refresh_fts(tx, &reference.id)?;
    Ok(())
}

pub(crate) fn load_collection_ids_for(
    conn: &Connection,
    reference_id: &str,
) -> Result<Vec<String>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT collection_id FROM reference_collections WHERE reference_id = ?1 ORDER BY collection_id",
    )?;
    let rows = stmt.query_map(params![reference_id], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub(crate) fn tx_refresh_fts(tx: &Transaction<'_>, reference_id: &str) -> Result<(), StorageError> {
    tx.execute(
        "DELETE FROM references_fts WHERE reference_id = ?1",
        params![reference_id],
    )?;
    tx.execute(
        r#"INSERT INTO references_fts (
            reference_id, title, authors, abstract_text, container_title, doi, citekey, tags, notes, pdf_text
        )
        SELECT
            r.id,
            r.title,
            COALESCE((SELECT group_concat(
                CASE WHEN COALESCE(literal_name, '') <> '' THEN literal_name
                     ELSE (family_name || ' ' || given_name) END, ' ')
                FROM reference_authors WHERE reference_id = r.id), ''),
            r.abstract_text,
            r.container_title,
            r.doi,
            r.citekey,
            COALESCE((SELECT group_concat(t.name, ' ') FROM reference_tags rt JOIN tags t ON t.id = rt.tag_id WHERE rt.reference_id = r.id), ''),
            COALESCE((SELECT group_concat(COALESCE(n.content_md, '') || ' ' || COALESCE(n.quoted_text, ''), ' ') FROM notes n WHERE n.reference_id = r.id), ''),
            COALESCE((SELECT group_concat(pt.text_content, ' ') FROM pdf_texts pt JOIN attachments a ON a.id = pt.attachment_id WHERE a.reference_id = r.id), '')
        FROM "references" r WHERE r.id = ?1"#,
        params![reference_id],
    )?;
    Ok(())
}

/// Membangun ulang **seluruh** indeks FTS dalam satu perintah set-based.
///
/// `tx_refresh_fts` memakai `DELETE ... WHERE reference_id = ?1`; karena `reference_id` adalah
/// kolom `UNINDEXED`, FTS5 harus memindai seluruh tabel indeks pada setiap panggilan. Saat impor
/// massal (mis. 10.000 referensi) pola per-baris itu menjadi O(N²): tolok ukur `A-P4-09` mencatat
/// **185 detik** hanya untuk tahap indeks. Untuk impor, indeks dikosongkan lalu diisi sekali
/// dengan satu `INSERT ... SELECT` sehingga biayanya linear. Hasil indeks identik dengan
/// `tx_refresh_fts` per baris (kolom dan ekspresi sama).
pub(crate) fn tx_rebuild_fts_all(tx: &Transaction<'_>) -> Result<(), StorageError> {
    tx.execute("DELETE FROM references_fts", [])?;
    tx.execute(
        r#"INSERT INTO references_fts (
            reference_id, title, authors, abstract_text, container_title, doi, citekey, tags, notes, pdf_text
        )
        SELECT
            r.id,
            r.title,
            COALESCE((SELECT group_concat(
                CASE WHEN COALESCE(literal_name, '') <> '' THEN literal_name
                     ELSE (family_name || ' ' || given_name) END, ' ')
                FROM reference_authors WHERE reference_id = r.id), ''),
            r.abstract_text,
            r.container_title,
            r.doi,
            r.citekey,
            COALESCE((SELECT group_concat(t.name, ' ') FROM reference_tags rt JOIN tags t ON t.id = rt.tag_id WHERE rt.reference_id = r.id), ''),
            COALESCE((SELECT group_concat(COALESCE(n.content_md, '') || ' ' || COALESCE(n.quoted_text, ''), ' ') FROM notes n WHERE n.reference_id = r.id), ''),
            COALESCE((SELECT group_concat(pt.text_content, ' ') FROM pdf_texts pt JOIN attachments a ON a.id = pt.attachment_id WHERE a.reference_id = r.id), '')
        FROM "references" r"#,
        [],
    )?;
    Ok(())
}

/// Snapshot keadaan referensi + relasi koleksinya untuk mekanisme Undo/Redo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct UndoEntry {
    pub reference: Reference,
    pub collection_ids: Vec<String>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub pdf_texts: Vec<(String, String)>,
    #[serde(default)]
    pub notes: Vec<Note>,
}

/// Angka-angka sidebar dalam satu kali baca agregat (audit `A-P2-01`, `A-P2-13`).
///
/// `refresh_sidebar` sebelumnya memanggil `list_references` sekali per koleksi (pola N+1) dan
/// menelan galat lewat `unwrap_or_default()`, sehingga kerusakan basis data tampil sebagai
/// "0 referensi". Struktur ini membedakan "kosong" (semua angka 0) dari galat baca (dikembalikan
/// sebagai `Err`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SidebarCounts {
    /// Total referensi aktif (tidak di Trash).
    pub active_total: usize,
    /// Referensi aktif yang belum masuk koleksi mana pun.
    pub unfiled: usize,
    /// Isi Trash.
    pub trash: usize,
    /// id koleksi → jumlah referensi aktif yang langsung terkait.
    pub per_collection: std::collections::BTreeMap<String, usize>,
    /// id koleksi → jumlah termasuk seluruh subfolder.
    pub recursive: std::collections::BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct UndoSnapshot {
    pub label: String,
    pub affected_ids: Vec<String>,
    pub entries: Vec<UndoEntry>,
}

pub(crate) fn build_undo_snapshot(
    conn: &Connection,
    label: &str,
    ids: &[String],
) -> Result<UndoSnapshot, StorageError> {
    let mut entries = Vec::new();
    for id in ids {
        if let Some(reference) = load_reference_by_id(conn, id)? {
            let col_ids = load_collection_ids_for(conn, id)?;
            let mut att_stmt = conn.prepare(
                "SELECT id, reference_id, kind, relative_path, original_filename, sha256, file_size, page_count, is_scanned, extracted_text_indexed, added_at FROM attachments WHERE reference_id = ?1",
            )?;
            let att_rows = att_stmt.query_map(params![id], |r| {
                Ok(Attachment {
                    id: r.get(0)?,
                    reference_id: r.get(1)?,
                    kind: r.get(2)?,
                    relative_path: r.get(3)?,
                    original_filename: r.get(4)?,
                    sha256: r.get(5)?,
                    file_size: u64::try_from(r.get::<_, i64>(6)?).unwrap_or(0),
                    page_count: r.get::<_, Option<i64>>(7)?.map(|p| p as u32),
                    is_scanned: r.get::<_, i64>(8)? != 0,
                    extracted_text_indexed: r.get::<_, i64>(9)? != 0,
                    added_at: r.get(10)?,
                })
            })?;
            let attachments = att_rows.collect::<Result<Vec<_>, _>>()?;
            let mut pt_stmt = conn.prepare(
                "SELECT pt.attachment_id, pt.text_content FROM pdf_texts pt JOIN attachments a ON a.id = pt.attachment_id WHERE a.reference_id = ?1",
            )?;
            let pt_rows = pt_stmt.query_map(params![id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            let pdf_texts = pt_rows.collect::<Result<Vec<_>, _>>()?;
            let notes = notes_for_ref_conn(conn, id)?;
            entries.push(UndoEntry {
                reference,
                collection_ids: col_ids,
                attachments,
                pdf_texts,
                notes,
            });
        }
    }
    Ok(UndoSnapshot {
        label: label.to_string(),
        affected_ids: ids.to_vec(),
        entries,
    })
}

pub(crate) fn notes_for_ref_conn(
    conn: &Connection,
    reference_id: &str,
) -> Result<Vec<Note>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, reference_id, page_number, quoted_text, content_md, color, created_at, updated_at FROM notes WHERE reference_id = ?1 ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map(params![reference_id], |row| {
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

/// Memuat kembali tumpukan undo dari tabel `undo_log` saat basis data dibuka (audit `A-P2-04`).
///
/// Sebelumnya riwayat undo hanya hidup di memori sehingga hilang total setelah aplikasi
/// ditutup, sementara tabelnya tetap menumpuk di disk. Baris yang gagal di-parse dilewati
/// (satu entri rusak tidak boleh menghalangi pembukaan pustaka), tetapi galat SQL tetap
/// dipropagasikan agar korupsi nyata tidak tersembunyi.
pub(crate) fn load_recent_undo_snapshots(
    conn: &Connection,
    limit: usize,
) -> Result<Vec<UndoSnapshot>, StorageError> {
    let mut stmt = conn.prepare("SELECT snapshot_json FROM undo_log ORDER BY id DESC LIMIT ?1")?;
    let rows = stmt.query_map(params![limit as i64], |r| r.get::<_, String>(0))?;
    let mut snaps = Vec::new();
    for row in rows {
        let json = row?;
        if let Ok(snap) = serde_json::from_str::<UndoSnapshot>(&json) {
            snaps.push(snap);
        }
    }
    snaps.reverse();
    Ok(snaps)
}

pub(crate) fn push_undo_entry(conn: &Connection, entry: &UndoSnapshot) -> Result<(), StorageError> {
    let json = serde_json::to_string(entry).map_err(|e| StorageError::BackupFormat {
        reason: e.to_string(),
    })?;
    conn.execute(
        "INSERT INTO undo_log (label, snapshot_json, created_at) VALUES (?1, ?2, ?3)",
        params![entry.label, json, now_iso8601()],
    )?;
    // Batasi jumlah log yang disimpan di tabel agar tidak tumbuh tanpa batas (1000 terakhir).
    conn.execute(
        "DELETE FROM undo_log WHERE id NOT IN (SELECT id FROM undo_log ORDER BY id DESC LIMIT 1000)",
        [],
    )?;
    Ok(())
}

/// Lingkup daftar referensi yang diambil dari tabel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListScope {
    /// Semua referensi aktif (`is_trashed = 0`).
    All,
    /// Hanya yang ada di salah satu koleksi (atau koleksi keturunannya bila `include_subfolders` true).
    Collection {
        collection_id: String,
        include_subfolders: bool,
    },
    /// Hanya referensi yang belum masuk ke koleksi mana pun (`Unfiled`).
    Unfiled,
    /// Baru ditambahkan (7 hari terakhir berdasarkan `created_at`).
    RecentlyAdded,
    /// Semua item di Trash.
    Trash,
}

pub(crate) fn load_all_collections_map(
    conn: &Connection,
) -> Result<Vec<(String, Option<String>)>, StorageError> {
    let mut stmt = conn.prepare("SELECT id, parent_id FROM collections")?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Traversal iteratif (bebas stack overflow walaupun kedalaman folder bersarang ratusan level).
pub(crate) fn collect_descendant_ids(
    pairs: &[(String, Option<String>)],
    root_id: &str,
) -> Vec<String> {
    let mut result = vec![root_id.to_string()];
    let mut frontier = vec![root_id.to_string()];
    while let Some(current) = frontier.pop() {
        for (child_id, parent_opt) in pairs {
            if parent_opt.as_deref() == Some(current.as_str()) && !result.contains(child_id) {
                result.push(child_id.clone());
                frontier.push(child_id.clone());
            }
        }
    }
    result
}

/// Mengembalikan himpunan ID referensi yang memiliki duplikat DOI (non-kosong) atau judul ternormalisasi (≥ 15 karakter).
pub(crate) fn duplicate_reference_ids(refs: &[Reference]) -> std::collections::HashSet<String> {
    let mut doi_counts: HashMap<String, usize> = HashMap::new();
    let mut title_counts: HashMap<String, usize> = HashMap::new();
    for r in refs {
        let d = r.doi.trim().to_ascii_lowercase();
        if !d.is_empty() {
            *doi_counts.entry(d).or_insert(0) += 1;
        }
        let t = r.title.trim().to_ascii_lowercase();
        if t.chars().count() >= 15 {
            *title_counts.entry(t).or_insert(0) += 1;
        }
    }
    let mut out = std::collections::HashSet::new();
    for r in refs {
        let d = r.doi.trim().to_ascii_lowercase();
        let t = r.title.trim().to_ascii_lowercase();
        if (!d.is_empty() && doi_counts.get(&d).copied().unwrap_or(0) > 1)
            || (t.chars().count() >= 15 && title_counts.get(&t).copied().unwrap_or(0) > 1)
        {
            out.insert(r.id.clone());
        }
    }
    out
}

/// Menjamin citekey unik terhadap himpunan citekey yang sudah dipakai di batch (jauh lebih cepat untuk 10.000 baris).
pub(crate) fn reserve_unique_citekey(
    used: &mut std::collections::HashSet<String>,
    reference: &mut Reference,
) {
    let base = if reference.citekey.trim().is_empty() {
        let families: Vec<String> = reference.first_author_family().into_iter().collect();
        generate_citekey(
            "{author}{year}{firstword}",
            &families,
            reference.year,
            &reference.title,
        )
    } else {
        reference.citekey.trim().to_string()
    };
    if used.insert(base.to_ascii_lowercase()) {
        reference.citekey = base;
        return;
    }
    for n in 0..20_000_usize {
        let cand = if n < 26 {
            format!("{}{}", base, (b'a' + n as u8) as char)
        } else {
            format!("{base}{}", n + 1)
        };
        if used.insert(cand.to_ascii_lowercase()) {
            reference.citekey = cand;
            return;
        }
    }
    reference.citekey = format!("{base}_{}", generate_id().replace('-', ""));
}

/// Ringkasan hasil impor massal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BulkImportSummary {
    pub inserted: usize,
    pub merged_into_existing: usize,
    pub skipped_invalid: usize,
    pub inserted_ids: Vec<String>,
}

/// Pasangan referensi yang kemungkinan duplikat (untuk UI Duplicates dan deteksi cerdas).
#[derive(Debug, Clone)]
pub struct DuplicatePair {
    pub a: Reference,
    pub b: Reference,
    pub reason: String,
}
