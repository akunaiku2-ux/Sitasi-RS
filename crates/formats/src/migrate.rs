//! Migrasi read-only dari **salinan sementara** database Zotero (`zotero.sqlite`) dan
//! Mendeley Desktop (`*.sqlite`), serta impor berkas CSL-JSON / RIS / BibTeX yang menyertakan
//! tautan PDF lokal (`file`, `L1`, `local_pdf_hints`).
//!
//! Jaminan keamanan (`MASTER_PROMPT.md` §5.2):
//! - File database sumber milik Zotero/Mendeley **tidak pernah dibuka langsung oleh SQLite**
//!   (mencegah pembuatan atau perubahan file `-wal`/`-shm` di folder asli!).
//! - Fungsi ini menyalin file database beserta sidecar `-wal`/`-shm` (bila ada) ke folder sementara
//!   milik SitasiRS di `std::env::temp_dir()`, lalu membuka **salinan** itu dengan flag
//!   `SQLITE_OPEN_READ_ONLY` dan `PRAGMA query_only = ON`.
//! - Folder sementara selalu dihapus otomatis saat fungsi selesai (`Drop` guard).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, Row};
use serde_json::{Map, Value};
use sitasirs_core_model::{
    Author, AuthorRole, ItemType, MetadataSource, Reference, VerificationStatus,
};
use sitasirs_id_norm::{normalize_doi, normalize_isbn, normalize_issn};

use crate::{
    FormatError, ReferenceFormat, ensure_citekey_nonempty, import_from_path,
    normalize_local_candidate_path, parse_references,
};

/// Kandidat file PDF lokal yang ditemukan saat impor/migrasi (siap disalin ke `pdfs/` oleh pemanggil
/// lewat `LibraryDb::attach_pdf_from_disk`, sehingga DB SitasiRS hanya menyimpan *relative path* `pdfs/...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedPdfCandidate {
    pub reference_id: String,
    pub source_path: PathBuf,
    pub note: String,
}

/// Hasil pembacaan read-only salinan SQLite Zotero atau Mendeley.
#[derive(Debug, Clone, Default)]
pub struct SqliteMigrationSummary {
    /// `"zotero"` atau `"mendeley"`.
    pub source_kind: String,
    pub references: Vec<Reference>,
    pub linked_pdfs: Vec<LinkedPdfCandidate>,
    /// Pasangan `(reference.id, nama_koleksi)` hasil penelusuran folder koleksi di aplikasi asal.
    pub collections: Vec<(String, String)>,
    pub skipped_attachments: usize,
}

/// Penjaga folder sementara — dihapus otomatis walaupun terjadi error SQL di tengah jalan.
struct PrivateCopyDir {
    dir: PathBuf,
}

impl Drop for PrivateCopyDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn make_private_sqlite_copy(source: &Path) -> Result<(PrivateCopyDir, PathBuf), FormatError> {
    if !source.is_file() {
        return Err(FormatError::Io {
            path: source.to_path_buf(),
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "File database sumber tidak ditemukan",
            ),
        });
    }
    let stamp = format!(
        "sitasirs-migrate-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(stamp);
    fs::create_dir_all(&dir).map_err(|source_err| FormatError::Io {
        path: dir.clone(),
        source: source_err,
    })?;
    let guard = PrivateCopyDir { dir: dir.clone() };

    let fname = source
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("source.sqlite"));
    let dest_db = dir.join(fname);
    fs::copy(source, &dest_db).map_err(|source_err| FormatError::Io {
        path: dest_db.clone(),
        source: source_err,
    })?;
    // Salinan memuat pustaka pribadi: batasi ke pemilik saja (audit A-P1-01).
    restrict_to_owner(&dest_db);

    for suffix in ["-wal", "-shm"] {
        let mut orig_os = source.as_os_str().to_os_string();
        orig_os.push(suffix);
        let orig_side = PathBuf::from(orig_os);
        if orig_side.is_file() {
            let mut dest_os = dest_db.as_os_str().to_os_string();
            dest_os.push(suffix);
            let side_dest = PathBuf::from(dest_os);
            let _ = fs::copy(&orig_side, &side_dest);
            restrict_to_owner(&side_dest);
        }
    }
    Ok((guard, dest_db))
}

/// Membatasi izin berkas salinan DB ke pemilik saja (audit A-P1-01).
fn restrict_to_owner(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

fn open_readonly_copy(path: &Path) -> Result<Connection, FormatError> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| FormatError::Sqlite {
        kind: "read-only open".to_string(),
        message: e.to_string(),
    })?;
    conn.execute_batch("PRAGMA query_only = ON; PRAGMA busy_timeout = 5000;")
        .map_err(|e| FormatError::Sqlite {
            kind: "query_only pragma".to_string(),
            message: e.to_string(),
        })?;
    Ok(conn)
}

fn table_exists(conn: &Connection, table: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type IN ('table', 'view') AND name = ?1",
        rusqlite::params![table],
        |r| r.get::<_, i64>(0),
    )
    .map(|c| c > 0)
    .unwrap_or(false)
}

fn table_columns(conn: &Connection, table: &str) -> Vec<String> {
    let sql = format!("PRAGMA table_info({})", qident(table));
    let Ok(mut stmt) = conn.prepare(&sql) else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) else {
        return Vec::new();
    };
    rows.filter_map(Result::ok).collect()
}

fn pick_col(cols: &[String], candidates: &[&str]) -> Option<String> {
    for cand in candidates {
        if let Some(exact) = cols.iter().find(|c| c.eq_ignore_ascii_case(cand)) {
            return Some(exact.clone());
        }
    }
    None
}

fn qident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn string_col(row: &Row<'_>, idx: usize) -> rusqlite::Result<String> {
    let val: rusqlite::types::Value = row.get(idx)?;
    Ok(match val {
        rusqlite::types::Value::Null => String::new(),
        rusqlite::types::Value::Integer(i) => i.to_string(),
        rusqlite::types::Value::Real(f) => f.to_string(),
        rusqlite::types::Value::Text(s) => s,
        rusqlite::types::Value::Blob(_) => String::new(),
    })
}

fn sqlite_err(kind: &str, step: &str, e: rusqlite::Error) -> FormatError {
    FormatError::Sqlite {
        kind: kind.to_string(),
        message: format!("{step}: {e}"),
    }
}

// ---------------------------------------------------------------------------
// Impor dari file ekspor dengan tautan PDF lokal (`file` CSL-JSON, `L1` RIS, `file` BibTeX)
// ---------------------------------------------------------------------------

/// Menemukan file PDF lokal yang **benar-benar ada di disk** dari metadata `Reference` yang diimpor:
/// - `extra_json["file"]` (field `file` CSL-JSON Zotero / BetterBibTeX),
/// - `extra_json["ris_extra"]["l1"]` (tag `L1` RIS),
/// - `extra_json["bibtex_extra"]["file"]` (field `file` BibTeX/JabRef: `name:path:PDF` dipisah `;`),
/// - `extra_json["local_pdf_hints"]` (daftar hint lokal),
/// - `extra_json["attachment"]` (array objek `path` ala Mendeley CSL).
pub fn read_local_pdf_hints(r: &Reference, base_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut raws: Vec<String> = Vec::new();
    let m = r.extra_map();

    fn collect_val(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => {
                for part in s.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    // Format Zotero CSL-JSON `attachments:judul.pdf:/path/ke/judul.pdf`
                    // atau JabRef `Judul.pdf:/abs/path/judul.pdf:application/pdf`.
                    if part.contains(':') && !part.contains("://") {
                        let segs: Vec<&str> = part.split(':').collect();
                        if segs.len() >= 2 {
                            let cand_last = segs[segs.len() - 1];
                            if cand_last.to_ascii_lowercase().ends_with(".pdf") {
                                out.push(cand_last.to_string());
                                continue;
                            }
                            if segs.len() == 3 && !segs[1].is_empty() && segs[2].contains("pdf") {
                                out.push(segs[1].to_string());
                                continue;
                            }
                        }
                    }
                    out.push(part.to_string());
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    collect_val(item, out);
                }
            }
            Value::Object(o) => {
                for k in ["path", "file", "filename", "location", "url"] {
                    if let Some(p) = o.get(k).and_then(Value::as_str) {
                        out.push(p.to_string());
                        break;
                    }
                }
            }
            _ => {}
        }
    }

    for key in ["file", "local_pdf_hints", "attachment"] {
        if let Some(v) = m.get(key) {
            collect_val(v, &mut raws);
        }
    }
    if let Some(bib_extra) = m.get("bibtex_extra").and_then(Value::as_object) {
        if let Some(v) = bib_extra.get("file") {
            collect_val(v, &mut raws);
        }
    }
    if let Some(ris_extra) = m.get("ris_extra").and_then(Value::as_object) {
        if let Some(v) = ris_extra.get("l1") {
            collect_val(v, &mut raws);
        }
    }

    let mut out: Vec<PathBuf> = Vec::new();
    for raw in raws {
        if raw.to_ascii_lowercase().starts_with("internal-pdf://") {
            continue;
        }
        if let Some(p) = normalize_local_candidate_path(&raw, base_dir) {
            let looks_pdf = p
                .extension()
                .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("pdf"));
            if looks_pdf && p.is_file() && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Mengimpor berkas referensi (CSL-JSON dengan field `file`, RIS dengan `L1`, BibTeX dengan `file`, dll.)
/// dan mengumpulkan PDF lokal yang tersedia untuk disalin ke penyimpanan portabel SitasiRS.
pub fn import_with_linked_pdfs(
    path: &Path,
    format_override: Option<ReferenceFormat>,
) -> Result<(Vec<Reference>, Vec<LinkedPdfCandidate>), FormatError> {
    let base_dir = path.parent().map(Path::to_path_buf);
    let (refs, format) = if let Some(fmt) = format_override {
        let bytes = std::fs::read(path).map_err(|e| FormatError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;
        let text = crate::decode_reference_bytes(&bytes);
        (parse_references(&text, fmt)?, fmt)
    } else {
        let (fmt, items) = import_from_path(path)?;
        (items, fmt)
    };
    let mut linked = Vec::new();
    for r in &refs {
        let pdfs = read_local_pdf_hints(r, base_dir.as_deref());
        for p in pdfs {
            linked.push(LinkedPdfCandidate {
                reference_id: r.id.clone(),
                source_path: p,
                note: format!(
                    "Ditemukan otomatis dari format {} (field file/L1)",
                    format.label()
                ),
            });
        }
    }
    Ok((refs, linked))
}

// ---------------------------------------------------------------------------
// ZOTERO — read-only dari salinan sementara
// ---------------------------------------------------------------------------

pub fn import_from_zotero_sqlite_copy(
    zotero_sqlite_path: &Path,
) -> Result<SqliteMigrationSummary, FormatError> {
    let (sqlite_file, data_dir) = resolve_zotero_input(zotero_sqlite_path);
    let storage_dir = data_dir.join("storage");
    let (_guard, copy_path) = make_private_sqlite_copy(&sqlite_file)?;
    let conn = open_readonly_copy(&copy_path)?;

    if !table_exists(&conn, "itemData")
        || !table_exists(&conn, "fields")
        || !table_exists(&conn, "items")
    {
        return Err(FormatError::Sqlite {
            kind: "zotero".to_string(),
            message: "Database yang dipilih bukan skema zotero.sqlite (tabel items/fields/itemData tidak ditemukan)".to_string(),
        });
    }

    let mut item_types: HashMap<i64, String> = HashMap::new();
    if table_exists(&conn, "itemTypes") {
        let mut stmt = conn
            .prepare("SELECT itemTypeID, typeName FROM itemTypes")
            .map_err(|e| sqlite_err("zotero", "itemTypes", e))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| sqlite_err("zotero", "itemTypes rows", e))?;
        for (id, name) in rows.filter_map(Result::ok) {
            item_types.insert(id, name);
        }
    }

    let items_sql = if table_exists(&conn, "deletedItems") {
        "SELECT i.itemID, i.itemTypeID, i.key FROM items i LEFT JOIN deletedItems d ON d.itemID = i.itemID WHERE d.itemID IS NULL ORDER BY i.itemID".to_string()
    } else {
        "SELECT i.itemID, i.itemTypeID, i.key FROM items i ORDER BY i.itemID".to_string()
    };
    let mut stmt_items = conn
        .prepare(&items_sql)
        .map_err(|e| sqlite_err("zotero", "SELECT items", e))?;
    let raw_items = stmt_items
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| sqlite_err("zotero", "query items", e))?;
    let mut ordered_items: Vec<(i64, i64, String)> = Vec::new();
    for row in raw_items {
        let (item_id, type_id, key) = row.map_err(|e| sqlite_err("zotero", "baca item", e))?;
        let tname = item_types.get(&type_id).map(String::as_str).unwrap_or("");
        if matches!(tname, "attachment" | "note" | "annotation") {
            continue;
        }
        ordered_items.push((item_id, type_id, key));
    }

    let mut fields_by_item: HashMap<i64, HashMap<String, String>> = HashMap::new();
    {
        let sql_f = "SELECT di.itemID, f.fieldName, v.value FROM itemData di \
                     JOIN fields f ON f.fieldID = di.fieldID \
                     JOIN itemDataValues v ON v.valueID = di.valueID";
        let mut stmt_f = conn
            .prepare(sql_f)
            .map_err(|e| sqlite_err("zotero", "SELECT itemData", e))?;
        let frows = stmt_f
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| sqlite_err("zotero", "query itemData", e))?;
        for row in frows {
            let (iid, fname, val) = row.map_err(|e| sqlite_err("zotero", "baca field", e))?;
            fields_by_item.entry(iid).or_default().insert(fname, val);
        }
    }

    let mut creators_by_item: HashMap<i64, Vec<Author>> = HashMap::new();
    if table_exists(&conn, "itemCreators") && table_exists(&conn, "creators") {
        let has_ct = table_exists(&conn, "creatorTypes");
        let ctype_join = if has_ct {
            "LEFT JOIN creatorTypes ct ON ct.creatorTypeID = ic.creatorTypeID"
        } else {
            ""
        };
        let ctype_col = if has_ct {
            "COALESCE(ct.creatorType, 'author')"
        } else {
            "'author'"
        };
        let sql_c = format!(
            "SELECT ic.itemID, {ctype_col}, c.lastName, c.firstName, c.fieldMode FROM itemCreators ic \
             JOIN creators c ON c.creatorID = ic.creatorID {ctype_join} ORDER BY ic.itemID, \
             CASE WHEN {ctype_col} = 'author' THEN 0 ELSE 1 END, ic.orderIndex"
        );
        if let Ok(mut stmt_c) = conn.prepare(&sql_c) {
            if let Ok(crows) = stmt_c.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            }) {
                for (iid, ctype, last, first, field_mode) in crows.filter_map(Result::ok) {
                    let role = match ctype.as_str() {
                        "editor" => AuthorRole::Editor,
                        "translator" => AuthorRole::Translator,
                        _ => AuthorRole::Author,
                    };
                    let mut a = if field_mode == 1 || first.trim().is_empty() {
                        Author::literal(&last)
                    } else {
                        Author::person(&last, &first)
                    };
                    a.role = role;
                    creators_by_item.entry(iid).or_default().push(a);
                }
            }
        }
    }

    let mut tags_by_item: HashMap<i64, Vec<String>> = HashMap::new();
    if table_exists(&conn, "itemTags") && table_exists(&conn, "tags") {
        if let Ok(mut stmt_t) = conn
            .prepare("SELECT it.itemID, t.name FROM itemTags it JOIN tags t ON t.tagID = it.tagID")
        {
            if let Ok(trows) =
                stmt_t.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            {
                for (iid, t) in trows.filter_map(Result::ok) {
                    if !t.trim().is_empty() {
                        tags_by_item.entry(iid).or_default().push(t);
                    }
                }
            }
        }
    }

    let mut pdfs_by_parent: HashMap<i64, Vec<PathBuf>> = HashMap::new();
    let mut total_attachments_rows = 0_usize;
    if table_exists(&conn, "itemAttachments") {
        let ia_cols = table_columns(&conn, "itemAttachments");
        let link_mode_expr = if ia_cols.iter().any(|c| c.eq_ignore_ascii_case("linkMode")) {
            "ia.linkMode"
        } else {
            "0"
        };
        if ia_cols.iter().any(|c| c.eq_ignore_ascii_case("path")) {
            let sql_ia = format!(
                "SELECT ia.parentItemID, a.key, ia.path, {link_mode_expr} FROM itemAttachments ia \
                 JOIN items a ON a.itemID = ia.itemID"
            );
            if let Ok(mut stmt_ia) = conn.prepare(&sql_ia) {
                if let Ok(rows) = stmt_ia.query_map([], |r| {
                    Ok((
                        r.get::<_, Option<i64>>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<i64>>(3)?,
                    ))
                }) {
                    for (parent_opt, att_key, path_opt, mode_opt) in rows.filter_map(Result::ok) {
                        total_attachments_rows += 1;
                        let Some(pid) = parent_opt else { continue };
                        let mode = mode_opt.unwrap_or(0);
                        let raw_path = path_opt.unwrap_or_default();
                        if raw_path.is_empty() {
                            continue;
                        }
                        if let Some(p) = resolve_zotero_attachment_path(
                            &raw_path,
                            mode,
                            &att_key,
                            &storage_dir,
                            &data_dir,
                        ) {
                            pdfs_by_parent.entry(pid).or_default().push(p);
                        }
                    }
                }
            }
        }
    }

    let mut refs_out = Vec::with_capacity(ordered_items.len());
    let mut linked_pdfs = Vec::new();
    let mut local_id_by_zid: HashMap<i64, String> = HashMap::new();

    for (zid, type_id, key) in &ordered_items {
        let type_name = item_types.get(type_id).map(String::as_str).unwrap_or("");
        let empty_map = HashMap::new();
        let fm = fields_by_item.get(zid).unwrap_or(&empty_map);
        let authors_list = creators_by_item.get(zid).cloned().unwrap_or_default();

        let mut r = build_zotero_reference(
            *zid,
            type_name,
            key,
            fm,
            authors_list,
            tags_by_item.get(zid).cloned().unwrap_or_default(),
        );
        ensure_citekey_nonempty(&mut r);
        local_id_by_zid.insert(*zid, r.id.clone());

        if let Some(pdf_list) = pdfs_by_parent.get(zid) {
            for p in pdf_list {
                linked_pdfs.push(LinkedPdfCandidate {
                    reference_id: r.id.clone(),
                    source_path: p.clone(),
                    note: format!("PDF lokal Zotero (item key {key}) — hanya relative path disimpan di DB SitasiRS"),
                });
            }
        }
        refs_out.push(r);
    }

    let collections = build_zotero_collections(&conn, &local_id_by_zid);
    let linked_count = linked_pdfs.len();
    let skipped_attachments = total_attachments_rows.saturating_sub(linked_count);

    Ok(SqliteMigrationSummary {
        source_kind: "zotero".to_string(),
        references: refs_out,
        linked_pdfs,
        collections,
        skipped_attachments,
    })
}

fn resolve_zotero_input(input: &Path) -> (PathBuf, PathBuf) {
    if input.is_dir() {
        (input.join("zotero.sqlite"), input.to_path_buf())
    } else {
        let dir = input
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        (input.to_path_buf(), dir)
    }
}

fn collection_hierarchy_name(
    name: &str,
    parent: Option<i64>,
    cmap: &HashMap<i64, (String, Option<i64>)>,
) -> String {
    let mut parts = vec![name.to_string()];
    let mut cur = parent;
    let mut hops = 0;
    while let Some(pid) = cur {
        hops += 1;
        if hops > 32 {
            break;
        }
        match cmap.get(&pid) {
            Some((pname, ppid)) => {
                parts.push(pname.clone());
                cur = *ppid;
            }
            None => break,
        }
    }
    parts.reverse();
    parts.join("/")
}

fn build_zotero_collections(
    conn: &Connection,
    local_id_by_zid: &HashMap<i64, String>,
) -> Vec<(String, String)> {
    if !table_exists(conn, "collections") || !table_exists(conn, "collectionItems") {
        return Vec::new();
    }
    let col_names = table_columns(conn, "collections");
    let Some(cn_col) = pick_col(&col_names, &["collectionName", "name"]) else {
        return Vec::new();
    };
    let parent_expr = if col_names
        .iter()
        .any(|c| c.eq_ignore_ascii_case("parentCollectionID"))
    {
        "parentCollectionID"
    } else {
        "NULL"
    };
    let mut cmap: HashMap<i64, (String, Option<i64>)> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(&format!(
        "SELECT collectionID, {} , {} FROM collections",
        qident(&cn_col),
        parent_expr
    )) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
            ))
        }) {
            for (cid, name, pid) in rows.filter_map(Result::ok) {
                cmap.insert(cid, (name, pid));
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(mut stmt_ci) = conn.prepare("SELECT collectionID, itemID FROM collectionItems") {
        if let Ok(rows) = stmt_ci.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        {
            for (cid, iid) in rows.filter_map(Result::ok) {
                if let (Some(lid), Some((cname, ppid))) =
                    (local_id_by_zid.get(&iid), cmap.get(&cid))
                {
                    out.push((lid.clone(), collection_hierarchy_name(cname, *ppid, &cmap)));
                }
            }
        }
    }
    out
}

fn resolve_zotero_attachment_path(
    raw: &str,
    mode: i64,
    att_item_key: &str,
    storage_dir: &Path,
    data_dir: &Path,
) -> Option<PathBuf> {
    if mode >= 2 {
        return None; // Link URL, bukan file lokal.
    }
    let candidates: Vec<PathBuf> = if let Some(rest) = raw.strip_prefix("storage:") {
        let fname = rest.trim_start_matches(['/', '\\']);
        vec![storage_dir.join(att_item_key).join(fname)]
    } else if raw.starts_with("file://") {
        vec![PathBuf::from(decode_file_url(raw))]
    } else if let Some(fname) = raw.strip_prefix("attachments:") {
        vec![data_dir.join(fname.trim_start_matches('/'))]
    } else if raw.starts_with('/') || (raw.len() >= 3 && raw.as_bytes()[1] == b':') {
        vec![PathBuf::from(raw)]
    } else {
        vec![storage_dir.join(att_item_key).join(raw), data_dir.join(raw)]
    };
    candidates.into_iter().find(|c| c.is_file())
}

fn decode_file_url(url: &str) -> String {
    let s = url.trim();
    let body = if let Some(rest) = s.strip_prefix("file://localhost/") {
        format!("/{rest}")
    } else if let Some(rest) = s.strip_prefix("file:///") {
        if rest.len() >= 2 && rest.as_bytes()[1] == b':' {
            rest.to_string()
        } else {
            format!("/{rest}")
        }
    } else if let Some(rest) = s.strip_prefix("file://") {
        rest.to_string()
    } else {
        s.to_string()
    };
    percent_decode(&body)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = char::from(bytes[i + 1]).to_digit(16);
            let l = char::from(bytes[i + 2]).to_digit(16);
            if let (Some(hv), Some(lv)) = (h, l) {
                out.push((u8::try_from(hv).unwrap_or(0) << 4) | u8::try_from(lv).unwrap_or(0));
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn build_zotero_reference(
    zid: i64,
    type_name: &str,
    zkey: &str,
    fm: &HashMap<String, String>,
    authors: Vec<Author>,
    tags: Vec<String>,
) -> Reference {
    let item_type = match type_name {
        "journalArticle" => ItemType::ArticleJournal,
        "magazineArticle" => ItemType::ArticleMagazine,
        "newspaperArticle" => ItemType::ArticleNewspaper,
        "book" => ItemType::Book,
        "bookSection" | "bookChapter" => ItemType::Chapter,
        "conferencePaper" => ItemType::PaperConference,
        "thesis" => ItemType::Thesis,
        "report" => ItemType::Report,
        "webpage" => ItemType::Webpage,
        "preprint" => ItemType::Preprint,
        "manuscript" => ItemType::Manuscript,
        "patent" => ItemType::Patent,
        "dataset" => ItemType::Dataset,
        "computerProgram" => ItemType::Software,
        "artwork" => ItemType::Graphic,
        "map" => ItemType::Map,
        "audioRecording" => ItemType::Song,
        "videoRecording" => ItemType::MotionPicture,
        "presentation" => ItemType::Speech,
        "interview" => ItemType::Interview,
        "letter" | "email" => ItemType::PersonalCommunication,
        "statute" | "bill" => ItemType::Legislation,
        "case" => ItemType::LegalCase,
        _ => ItemType::from_str_opt(type_name).unwrap_or(ItemType::Document),
    };
    let get = |keys: &[&str]| -> String {
        for k in keys {
            if let Some(v) = fm.get(*k) {
                if !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
        }
        String::new()
    };

    let mut r = Reference {
        item_type,
        title: get(&["title"]),
        short_title: fm
            .get("shortTitle")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        container_title: get(&[
            "publicationTitle",
            "bookTitle",
            "proceedingsTitle",
            "encyclopediaTitle",
            "dictionaryTitle",
            "websiteTitle",
            "forumTitle",
            "seriesTitle",
        ]),
        publisher: get(&["publisher", "institution", "university"]),
        publisher_place: get(&["place"]),
        volume: get(&["volume"]),
        issue: get(&["issue"]),
        pages: get(&["pages"]).replace('–', "-"),
        edition: get(&["edition"]),
        language: get(&["language"]),
        abstract_text: get(&["abstractNote"]),
        url: get(&["url"]),
        accessed_date: get(&["accessDate"]),
        authors,
        tags,
        metadata_source: MetadataSource::ZoteroMigration,
        verification_status: VerificationStatus::NeedsReview,
        confidence_score: 75,
        verification_reason: "Dimigrasi read-only dari salinan database Zotero".to_string(),
        ..Reference::default()
    };

    r.doi = normalize_doi(&get(&["DOI", "doi"]))
        .or_else(|| normalize_doi(&r.url))
        .unwrap_or_default();
    let isbn_raw = get(&["ISBN"]);
    r.isbn = normalize_isbn(&isbn_raw).unwrap_or(isbn_raw);
    let issn_raw = get(&["ISSN"]);
    r.issn = normalize_issn(&issn_raw).unwrap_or(issn_raw);

    let date_str = get(&["date"]);
    if !date_str.is_empty() {
        let (y, m, d) = parse_flexible_date(&date_str);
        r.year = y;
        r.month = m;
        r.day = d;
    }

    let extra_str = fm.get("extra").map(String::as_str).unwrap_or("");
    let mut extra_obj = Map::new();
    extra_obj.insert(
        "zotero_item_key".to_string(),
        Value::String(zkey.to_string()),
    );
    extra_obj.insert("zotero_item_id".to_string(), Value::from(zid));
    if !type_name.is_empty() {
        extra_obj.insert(
            "zotero_type_name".to_string(),
            Value::String(type_name.to_string()),
        );
    }
    if !extra_str.trim().is_empty() {
        extra_obj.insert(
            "zotero_extra_note".to_string(),
            Value::String(extra_str.trim().to_string()),
        );
        let extra_lines_src = extra_str.replace("\\n", "\n");
        for line in extra_lines_src.lines() {
            let l = line.trim();
            if let Some(rest) = l
                .strip_prefix("Citation Key:")
                .or_else(|| l.strip_prefix("citation-key:"))
            {
                r.citekey = rest.trim().to_string();
            } else if l.to_ascii_lowercase().starts_with("pmid:") {
                let pmid = l
                    .split_once(':')
                    .map(|x| x.1.trim().to_string())
                    .unwrap_or_default();
                if r.pmid.is_empty() {
                    r.pmid = sitasirs_id_norm::normalize_pmid(&pmid).unwrap_or(pmid);
                }
            } else if l.to_ascii_lowercase().starts_with("arxiv:") {
                let val = l.split_once(':').map(|x| x.1.trim()).unwrap_or("");
                r.arxiv_id =
                    sitasirs_id_norm::normalize_arxiv_id(val).unwrap_or_else(|| val.to_string());
            }
        }
    }
    if r.pmid.is_empty() {
        if let Some(pmid) = fm.get("PMID") {
            r.pmid = sitasirs_id_norm::normalize_pmid(pmid).unwrap_or_else(|| pmid.clone());
        }
    }
    r.extra_json = Value::Object(extra_obj).to_string();
    r
}

fn parse_flexible_date(raw: &str) -> (Option<i32>, Option<u32>, Option<u32>) {
    let s = raw.trim();
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() >= 2
        && parts[0].trim().len() == 4
        && parts[0].trim().chars().all(|c| c.is_ascii_digit())
    {
        let y = parts[0].trim().parse::<i32>().ok();
        let m = parts[1]
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|m| (1..=12).contains(m));
        let d = if m.is_some() {
            parts
                .get(2)
                .and_then(|t| t.chars().take(2).collect::<String>().parse::<u32>().ok())
                .filter(|d| (1..=31).contains(d))
        } else {
            None
        };
        return (y, m, d);
    }
    let mut year = None;
    let mut month = None;
    let mut day = None;
    for tok in s.split_whitespace() {
        let digits: String = tok.chars().filter(char::is_ascii_digit).collect();
        if digits.len() == 4 && year.is_none() {
            year = digits.parse::<i32>().ok();
        } else if month.is_none() {
            if let Some(m) = parse_month_name_en_or_id(tok) {
                month = Some(m);
            } else if digits.len() <= 2 && !digits.is_empty() {
                day = digits.parse::<u32>().ok().filter(|d| (1..=31).contains(d));
            }
        } else if day.is_none() && digits.len() <= 2 && !digits.is_empty() {
            day = digits.parse::<u32>().ok().filter(|d| (1..=31).contains(d));
        }
    }
    (year, month, day)
}

fn parse_month_name_en_or_id(s: &str) -> Option<u32> {
    let low = s
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_ascii_lowercase();
    let names = [
        ("jan", 1_u32),
        ("feb", 2),
        ("mar", 3),
        ("apr", 4),
        ("may", 5),
        ("mei", 5),
        ("jun", 6),
        ("jul", 7),
        ("aug", 8),
        ("agu", 8),
        ("sep", 9),
        ("oct", 10),
        ("okt", 10),
        ("nov", 11),
        ("dec", 12),
        ("des", 12),
    ];
    names
        .iter()
        .find(|(n, _)| low.starts_with(n))
        .map(|(_, m)| *m)
}

// ---------------------------------------------------------------------------
// MENDELEY DESKTOP — read-only dari salinan sementara
// ---------------------------------------------------------------------------

pub fn import_from_mendeley_sqlite_copy(
    mendeley_sqlite_path: &Path,
) -> Result<SqliteMigrationSummary, FormatError> {
    if mendeley_sqlite_path.is_dir() {
        let mut found: Option<PathBuf> = None;
        if let Ok(rd) = fs::read_dir(mendeley_sqlite_path) {
            for entry in rd.filter_map(Result::ok) {
                let p = entry.path();
                if p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sqlite"))
                {
                    found = Some(p);
                    break;
                }
            }
        }
        let path_to_use = found.ok_or_else(|| FormatError::Sqlite {
            kind: "mendeley".to_string(),
            message: format!(
                "Tidak ditemukan file *.sqlite di folder {}",
                mendeley_sqlite_path.display()
            ),
        })?;
        return import_from_mendeley_sqlite_copy(&path_to_use);
    }

    let (_guard, copy_path) = make_private_sqlite_copy(mendeley_sqlite_path)?;
    let conn = open_readonly_copy(&copy_path)?;

    if !table_exists(&conn, "Documents") {
        return Err(FormatError::Sqlite {
            kind: "mendeley".to_string(),
            message: "Database yang dipilih bukan skema SQLite Mendeley Desktop (tabel `Documents` tidak ditemukan)".to_string(),
        });
    }

    let doc_cols = table_columns(&conn, "Documents");
    let id_col = pick_col(&doc_cols, &["id", "documentId"]).unwrap_or_else(|| "id".to_string());
    let wanted_map: &[(&str, &[&str])] = &[
        ("title", &["title"]),
        ("year", &["year"]),
        ("doi", &["doi", "DOI"]),
        ("url", &["url"]),
        ("abstract", &["abstract"]),
        ("volume", &["volume"]),
        ("issue", &["issue"]),
        ("pages", &["pages", "pageRange"]),
        ("publisher", &["publisher"]),
        ("place", &["place", "publisherPlace", "city"]),
        ("type", &["type"]),
        ("issn", &["issn", "ISSN"]),
        ("isbn", &["isbn", "ISBN"]),
        ("citekey", &["citationKey", "citekey", "citeKey"]),
        ("language", &["language"]),
        ("edition", &["edition"]),
        ("extra", &["extra"]),
        ("pmid", &["pmid"]),
        (
            "containerTitle",
            &["publication", "sourceTitle", "journalTitle"],
        ),
    ];
    let mut select_exprs: Vec<String> = vec![qident(&id_col)];
    let mut logical_keys: Vec<&str> = vec!["__id"];
    for (logical, candidates) in wanted_map {
        if let Some(real) = pick_col(&doc_cols, candidates) {
            select_exprs.push(qident(&real));
            logical_keys.push(logical);
        }
    }
    let deleted_col = pick_col(&doc_cols, &["deleted", "isDeleted"]);
    let where_clause = deleted_col.map_or_else(String::new, |dc| {
        format!(" WHERE ({0} IS NULL OR {0} = 0) ", qident(&dc))
    });
    let sql_docs = format!(
        "SELECT {} FROM Documents{where_clause} ORDER BY {}",
        select_exprs.join(", "),
        qident(&id_col)
    );
    let mut stmt_d = conn
        .prepare(&sql_docs)
        .map_err(|e| sqlite_err("mendeley", "Query tabel Documents gagal", e))?;
    let drows = stmt_d
        .query_map([], |row| {
            let mut map = BTreeMap::new();
            for (idx, key) in logical_keys.iter().enumerate() {
                map.insert((*key).to_string(), string_col(row, idx)?);
            }
            Ok(map)
        })
        .map_err(|e| sqlite_err("mendeley", "Baca baris Documents", e))?;

    let mut refs_by_mendid: BTreeMap<i64, Reference> = BTreeMap::new();
    for row_res in drows {
        let map = row_res.map_err(|e| sqlite_err("mendeley", "Konversi baris Documents", e))?;
        let getm = |k: &str| {
            map.get(k)
                .map(String::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let mendid = getm("__id").parse::<i64>().unwrap_or(-1);
        let type_field = getm("type");
        let mut r = Reference {
            item_type: mendeley_item_type(&type_field, &getm("issn")),
            title: getm("title"),
            container_title: getm("containerTitle"),
            publisher: getm("publisher"),
            publisher_place: getm("place"),
            volume: getm("volume"),
            issue: getm("issue"),
            pages: getm("pages").replace('–', "-"),
            edition: getm("edition"),
            language: getm("language"),
            abstract_text: getm("abstract"),
            url: getm("url"),
            citekey: getm("citekey"),
            authors: Vec::new(),
            tags: Vec::new(),
            metadata_source: MetadataSource::MendeleyMigration,
            verification_status: VerificationStatus::NeedsReview,
            confidence_score: 72,
            verification_reason: "Dimigrasi read-only dari salinan database Mendeley Desktop"
                .to_string(),
            ..Reference::default()
        };
        r.doi = normalize_doi(&getm("doi"))
            .unwrap_or_else(|| normalize_doi(&r.url).unwrap_or_default());
        r.isbn = normalize_isbn(&getm("isbn")).unwrap_or_default();
        let issn_m = getm("issn");
        let issn_opt = normalize_issn(&issn_m).or_else(|| crate::normalize_issn_shape(&issn_m));
        if let Some(issn_or_isbn) = issn_opt {
            r.issn = issn_or_isbn;
        } else if r.isbn.is_empty() {
            if let Some(isbn2) = normalize_isbn(&getm("issn")) {
                r.isbn = isbn2;
            }
        }
        if !getm("year").is_empty() {
            r.year = getm("year").get(..4).and_then(|y| y.parse::<i32>().ok());
        }
        let pmid_field = getm("pmid");
        if !pmid_field.is_empty() {
            r.pmid = sitasirs_id_norm::normalize_pmid(&pmid_field).unwrap_or(pmid_field);
        } else if let Some(p) = extract_pmid_from_url(&r.url) {
            r.pmid = p;
        }
        let mut extra_map = Map::new();
        if !type_field.is_empty() {
            extra_map.insert("mendeley_type_raw".to_string(), Value::String(type_field));
        }
        if !getm("extra").is_empty() {
            extra_map.insert("mendeley_extra".to_string(), Value::String(getm("extra")));
        }
        r.extra_json = Value::Object(extra_map).to_string();
        ensure_citekey_nonempty(&mut r);
        refs_by_mendid.insert(mendid, r);
    }

    load_mendeley_contributors(&conn, &mut refs_by_mendid);
    load_mendeley_keywords(&conn, &mut refs_by_mendid);
    let collections = load_mendeley_collections(&conn, &refs_by_mendid);
    let linked_pdfs = load_mendeley_pdfs(&conn, &refs_by_mendid);

    Ok(SqliteMigrationSummary {
        source_kind: "mendeley".to_string(),
        references: refs_by_mendid.into_values().collect(),
        linked_pdfs,
        collections,
        skipped_attachments: 0,
    })
}

fn extract_pmid_from_url(url: &str) -> Option<String> {
    if url.contains("pubmed.ncbi.nlm.nih.gov/") || url.contains("ncbi.nlm.nih.gov/pubmed/") {
        let digits: String = url
            .rsplit('/')
            .next()
            .unwrap_or("")
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !digits.is_empty() {
            return Some(digits);
        }
    }
    None
}

fn mendeley_item_type(raw: &str, issn: &str) -> ItemType {
    let t = raw.trim().to_ascii_lowercase();
    match t.as_str() {
        "book" => return ItemType::Book,
        "book section" | "book chapter" | "chapter" => return ItemType::Chapter,
        "conference proceedings" | "conference paper" | "conference" => {
            return ItemType::PaperConference;
        }
        "thesis" | "dissertation" => return ItemType::Thesis,
        "report" => return ItemType::Report,
        "web page" | "webpage" | "electronic" => return ItemType::Webpage,
        "magazine article" => return ItemType::ArticleMagazine,
        "newspaper article" => return ItemType::ArticleNewspaper,
        "patent" => return ItemType::Patent,
        _ => {}
    }
    if t.contains("journal") {
        return ItemType::ArticleJournal;
    }
    if let Ok(code) = t.parse::<i64>() {
        return match code {
            1 => ItemType::ArticleJournal,
            2 => ItemType::Book,
            3 | 4 => ItemType::Chapter,
            5 => ItemType::ArticleMagazine,
            6 => ItemType::ArticleNewspaper,
            7 | 8 => ItemType::PaperConference,
            9 => ItemType::Thesis,
            10 => ItemType::Report,
            11 => ItemType::Webpage,
            12 => ItemType::Patent,
            _ => {
                if !issn.trim().is_empty() {
                    ItemType::ArticleJournal
                } else {
                    ItemType::Document
                }
            }
        };
    }
    if !issn.trim().is_empty() {
        ItemType::ArticleJournal
    } else {
        ItemType::Document
    }
}

fn load_mendeley_contributors(conn: &Connection, refs_by_mendid: &mut BTreeMap<i64, Reference>) {
    if !table_exists(conn, "DocumentContributors") || !table_exists(conn, "Contributors") {
        return;
    }
    let dc_cols = table_columns(conn, "DocumentContributors");
    let c_cols = table_columns(conn, "Contributors");
    let Some(dc_doc_col) = pick_col(&dc_cols, &["document", "documentId"]) else {
        return;
    };
    let Some(dc_cont_col) = pick_col(&dc_cols, &["contributor", "contributorId"]) else {
        return;
    };
    let Some(c_id_col) = pick_col(&c_cols, &["id"]) else {
        return;
    };
    let last_expr = pick_col(&c_cols, &["lastnames", "lastName", "surname"])
        .map_or_else(|| "''".to_string(), |s| qident(&s));
    let first_expr = pick_col(&c_cols, &["firstnames", "firstName", "givenName"])
        .map_or_else(|| "''".to_string(), |s| qident(&s));
    let role_expr = pick_col(&dc_cols, &["role", "type"])
        .map_or_else(|| "'author'".to_string(), |s| qident(&s));
    let ord_expr = pick_col(&dc_cols, &["order", "position", "index"])
        .map_or_else(|| "0".to_string(), |s| qident(&s));

    let sql = format!(
        "SELECT dc.{dcol}, {last}, {first}, {role} FROM DocumentContributors dc \
         JOIN Contributors c ON dc.{ccol} = c.{cid} ORDER BY {ord}",
        dcol = qident(&dc_doc_col),
        last = last_expr,
        first = first_expr,
        role = role_expr,
        ord = ord_expr,
        ccol = qident(&dc_cont_col),
        cid = qident(&c_id_col),
    );
    let mut by_mendid: HashMap<i64, Vec<Author>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(&sql) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                string_col(r, 1)?,
                string_col(r, 2)?,
                string_col(r, 3)?,
            ))
        }) {
            for (doc_id, last, first, role_s) in rows.filter_map(Result::ok) {
                let role_low = role_s.to_ascii_lowercase();
                let role = if role_low.contains("editor") {
                    AuthorRole::Editor
                } else if role_low.contains("translat") {
                    AuthorRole::Translator
                } else {
                    AuthorRole::Author
                };
                let mut a = if first.trim().is_empty() {
                    Author::literal(&last)
                } else {
                    Author::person(&last, &first)
                };
                a.role = role;
                by_mendid.entry(doc_id).or_default().push(a);
            }
        }
    }
    for (mendid, authors) in by_mendid {
        if let Some(r) = refs_by_mendid.get_mut(&mendid) {
            r.authors = authors;
        }
    }
}

fn load_mendeley_keywords(conn: &Connection, refs_by_mendid: &mut BTreeMap<i64, Reference>) {
    let by_mendid: HashMap<i64, Vec<String>> = if table_exists(conn, "DocumentKeywords") {
        let dc = table_columns(conn, "DocumentKeywords");
        let doc_col =
            pick_col(&dc, &["document", "documentId"]).unwrap_or_else(|| "document".to_string());
        let kw_col =
            pick_col(&dc, &["keyword", "keywordId"]).unwrap_or_else(|| "keyword".to_string());
        if table_exists(conn, "Keywords") {
            let kc = table_columns(conn, "Keywords");
            let kid = pick_col(&kc, &["id"]).unwrap_or_else(|| "id".to_string());
            let kname =
                pick_col(&kc, &["name", "keyword", "title"]).unwrap_or_else(|| "name".to_string());
            let sql = format!(
                "SELECT dk.{dc}, k.{kn} FROM DocumentKeywords dk JOIN Keywords k ON k.{kid} = dk.{kc}",
                dc = qident(&doc_col),
                kn = qident(&kname),
                kid = qident(&kid),
                kc = qident(&kw_col),
            );
            collect_mendid_string_pairs(conn, &sql)
        } else {
            let sql = format!(
                "SELECT {dc}, {kc} FROM DocumentKeywords",
                dc = qident(&doc_col),
                kc = qident(&kw_col)
            );
            collect_mendid_string_pairs(conn, &sql)
        }
    } else {
        HashMap::new()
    };
    for (mendid, tags) in by_mendid {
        if let Some(r) = refs_by_mendid.get_mut(&mendid) {
            r.tags = tags;
        }
    }
}

fn collect_mendid_string_pairs(conn: &Connection, sql: &str) -> HashMap<i64, Vec<String>> {
    let mut out: HashMap<i64, Vec<String>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(sql) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, string_col(r, 1)?))) {
            for (doc_id, val) in rows.filter_map(Result::ok) {
                let clean = val.trim();
                if !clean.is_empty() {
                    let entry = out.entry(doc_id).or_default();
                    if !entry.iter().any(|x| x == clean) {
                        entry.push(clean.to_string());
                    }
                }
            }
        }
    }
    out
}

fn load_mendeley_collections(
    conn: &Connection,
    refs_by_mendid: &BTreeMap<i64, Reference>,
) -> Vec<(String, String)> {
    let folder_table = if table_exists(conn, "Folders") {
        "Folders"
    } else if table_exists(conn, "Collections") {
        "Collections"
    } else {
        return Vec::new();
    };
    let link_table = if table_exists(conn, "FolderDocument") {
        "FolderDocument"
    } else if table_exists(conn, "FolderDocuments") {
        "FolderDocuments"
    } else {
        return Vec::new();
    };
    let fc = table_columns(conn, folder_table);
    let name_col = pick_col(&fc, &["name", "title"]).unwrap_or_else(|| "name".to_string());
    let fid_col = pick_col(&fc, &["id"]).unwrap_or_else(|| "id".to_string());
    let lc = table_columns(conn, link_table);
    let Some(lf_col) = pick_col(&lc, &["folder", "folderId", "folderID", "collectionId"]) else {
        return Vec::new();
    };
    let Some(ld_col) = pick_col(&lc, &["document", "documentId"]) else {
        return Vec::new();
    };
    let mut names: HashMap<i64, String> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(&format!(
        "SELECT {} , {} FROM {folder_table}",
        qident(&fid_col),
        qident(&name_col)
    )) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        {
            for (id, name) in rows.filter_map(Result::ok) {
                names.insert(id, name);
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(mut stmt) = conn.prepare(&format!(
        "SELECT {} , {} FROM {link_table}",
        qident(&lf_col),
        qident(&ld_col)
    )) {
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))) {
            for (fid, did) in rows.filter_map(Result::ok) {
                if let (Some(r), Some(fname)) = (refs_by_mendid.get(&did), names.get(&fid)) {
                    out.push((r.id.clone(), fname.clone()));
                }
            }
        }
    }
    out
}

fn load_mendeley_pdfs(
    conn: &Connection,
    refs_by_mendid: &BTreeMap<i64, Reference>,
) -> Vec<LinkedPdfCandidate> {
    let mut out = Vec::new();
    for tname in ["DocumentFiles", "DocumentFile", "Files"] {
        if !table_exists(conn, tname) {
            continue;
        }
        let cols = table_columns(conn, tname);
        let Some(ld_col) = pick_col(&cols, &["document", "documentId"]) else {
            continue;
        };
        let Some(path_col) = pick_col(&cols, &["location", "path", "filePath", "filename"]) else {
            continue;
        };
        let sql = format!(
            "SELECT {} , {} FROM {}",
            qident(&ld_col),
            qident(&path_col),
            qident(tname)
        );
        if let Ok(mut stmt) = conn.prepare(&sql) {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, string_col(r, 1)?))) {
                for (did, raw_loc) in rows.filter_map(Result::ok) {
                    if raw_loc.starts_with("internal-pdf://") || raw_loc.trim().is_empty() {
                        continue;
                    }
                    let clean_loc = if raw_loc.starts_with("file://") {
                        decode_file_url(&raw_loc)
                    } else {
                        raw_loc
                    };
                    let p = PathBuf::from(clean_loc);
                    if p.is_file() {
                        if let Some(r) = refs_by_mendid.get(&did) {
                            out.push(LinkedPdfCandidate {
                                reference_id: r.id.clone(),
                                source_path: p,
                                note: "PDF lokal Mendeley Desktop (akan disalin ke pdfs/ SitasiRS)"
                                    .to_string(),
                            });
                        }
                    }
                }
            }
        }
        break;
    }
    out
}
