//! Skema SQLite berversi (`schema_migrations`) — `MASTER_PROMPT.md` Bagian 4.

use rusqlite::{Connection, params};

use crate::StorageError;
use sitasirs_core_model::now_iso8601;

const MIGRATIONS: &[(i64, &str, &str)] = &[
    (1, "initial_schema_wal_fts5", SCHEMA_V1_SQL),
    (2, "indeks_relasi_tag_dan_undo", SCHEMA_V2_SQL),
];

/// Migrasi v2 — indeks untuk jalur panas yang sebelumnya memindai tabel (audit `A-P2-07`).
///
/// Keberadaan langkah kedua ini sekaligus menjadi bukti bahwa tangga migrasi bekerja: pengguna
/// dengan basis data v1 akan dinaikkan ke v2 saat aplikasi dibuka, bukan dibiarkan di skema lama.
const SCHEMA_V2_SQL: &str = r#"
CREATE INDEX IF NOT EXISTS idx_ref_coll_ref ON reference_collections(reference_id, collection_id);
CREATE INDEX IF NOT EXISTS idx_ref_tags_ref ON reference_tags(reference_id);
CREATE INDEX IF NOT EXISTS idx_undo_log_created ON undo_log(created_at);
"#;

const SCHEMA_V1_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL DEFAULT '',
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS collections (
    id TEXT PRIMARY KEY,
    parent_id TEXT REFERENCES collections(id) ON DELETE SET NULL,
    name TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_collections_parent ON collections(parent_id, sort_order);

CREATE TABLE IF NOT EXISTS "references" (
    id TEXT PRIMARY KEY,
    citekey TEXT NOT NULL UNIQUE,
    item_type TEXT NOT NULL DEFAULT 'article-journal',
    title TEXT NOT NULL DEFAULT '',
    short_title TEXT NOT NULL DEFAULT '',
    container_title TEXT NOT NULL DEFAULT '',
    publisher TEXT NOT NULL DEFAULT '',
    publisher_place TEXT NOT NULL DEFAULT '',
    volume TEXT NOT NULL DEFAULT '',
    issue TEXT NOT NULL DEFAULT '',
    pages TEXT NOT NULL DEFAULT '',
    year INTEGER,
    month INTEGER,
    day INTEGER,
    edition TEXT NOT NULL DEFAULT '',
    language TEXT NOT NULL DEFAULT '',
    abstract_text TEXT NOT NULL DEFAULT '',
    url TEXT NOT NULL DEFAULT '',
    accessed_date TEXT NOT NULL DEFAULT '',
    doi TEXT NOT NULL DEFAULT '',
    isbn TEXT NOT NULL DEFAULT '',
    issn TEXT NOT NULL DEFAULT '',
    eissn TEXT NOT NULL DEFAULT '',
    pmid TEXT NOT NULL DEFAULT '',
    arxiv_id TEXT NOT NULL DEFAULT '',
    extra_json TEXT NOT NULL DEFAULT '{}',
    verification_status TEXT NOT NULL DEFAULT 'unresolved',
    confidence_score INTEGER NOT NULL DEFAULT 0,
    verification_reason TEXT NOT NULL DEFAULT '',
    metadata_source TEXT NOT NULL DEFAULT 'manual',
    reading_status TEXT NOT NULL DEFAULT 'unread',
    retraction_status TEXT NOT NULL DEFAULT 'none',
    retraction_note TEXT NOT NULL DEFAULT '',
    is_trashed INTEGER NOT NULL DEFAULT 0,
    trashed_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_references_doi ON "references"(doi COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_references_year ON "references"(year);
CREATE INDEX IF NOT EXISTS idx_references_trashed ON "references"(is_trashed, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_references_reading ON "references"(reading_status);

CREATE TABLE IF NOT EXISTS reference_authors (
    id TEXT PRIMARY KEY,
    reference_id TEXT NOT NULL REFERENCES "references"(id) ON DELETE CASCADE,
    role TEXT NOT NULL DEFAULT 'author',
    position INTEGER NOT NULL DEFAULT 0,
    family_name TEXT NOT NULL DEFAULT '',
    given_name TEXT NOT NULL DEFAULT '',
    suffix TEXT NOT NULL DEFAULT '',
    literal_name TEXT,
    is_single_name INTEGER NOT NULL DEFAULT 0,
    UNIQUE(reference_id, role, position)
);
CREATE INDEX IF NOT EXISTS idx_ref_authors_ref ON reference_authors(reference_id, position);

CREATE TABLE IF NOT EXISTS attachments (
    id TEXT PRIMARY KEY,
    reference_id TEXT NOT NULL REFERENCES "references"(id) ON DELETE CASCADE,
    kind TEXT NOT NULL DEFAULT 'pdf',
    relative_path TEXT NOT NULL,
    original_filename TEXT NOT NULL DEFAULT '',
    sha256 TEXT NOT NULL DEFAULT '',
    file_size INTEGER NOT NULL DEFAULT 0,
    page_count INTEGER,
    is_scanned INTEGER NOT NULL DEFAULT 0,
    extracted_text_indexed INTEGER NOT NULL DEFAULT 0,
    added_at TEXT NOT NULL,
    UNIQUE(reference_id, relative_path)
);
CREATE INDEX IF NOT EXISTS idx_attachments_ref ON attachments(reference_id);
CREATE INDEX IF NOT EXISTS idx_attachments_sha ON attachments(sha256);
CREATE INDEX IF NOT EXISTS idx_attachments_rel ON attachments(relative_path);

CREATE TABLE IF NOT EXISTS reference_collections (
    reference_id TEXT NOT NULL REFERENCES "references"(id) ON DELETE CASCADE,
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    PRIMARY KEY (reference_id, collection_id)
);
CREATE INDEX IF NOT EXISTS idx_ref_coll_col ON reference_collections(collection_id);

CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    color_hex TEXT NOT NULL DEFAULT '#5B6270'
);

CREATE TABLE IF NOT EXISTS reference_tags (
    reference_id TEXT NOT NULL REFERENCES "references"(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (reference_id, tag_id)
);
CREATE INDEX IF NOT EXISTS idx_ref_tags_tag ON reference_tags(tag_id);

CREATE TABLE IF NOT EXISTS smart_folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    filter_json TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    reference_id TEXT NOT NULL REFERENCES "references"(id) ON DELETE CASCADE,
    page_number INTEGER,
    quoted_text TEXT NOT NULL DEFAULT '',
    content_md TEXT NOT NULL DEFAULT '',
    color TEXT NOT NULL DEFAULT '#F5D76E',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_notes_ref ON notes(reference_id);

CREATE VIRTUAL TABLE IF NOT EXISTS references_fts USING fts5(
    reference_id UNINDEXED,
    title,
    authors,
    abstract_text,
    container_title,
    doi,
    citekey,
    tags,
    notes,
    pdf_text,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TABLE IF NOT EXISTS undo_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    label TEXT NOT NULL,
    snapshot_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pdf_texts (
    attachment_id TEXT PRIMARY KEY REFERENCES attachments(id) ON DELETE CASCADE,
    text_content TEXT NOT NULL DEFAULT ''
);
"#;

pub(crate) fn apply_pragmas(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        r#"
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA busy_timeout = 5000;
"#,
    )?;
    // Pastikan foreign_keys benar-benar ON di koneksi aktif (pragma ini tidak bisa di-set di dalam transaksi).
    let fk_on: i64 = conn.query_row("PRAGMA foreign_keys;", [], |r| r.get(0))?;
    if fk_on != 1 {
        conn.pragma_update(None, "foreign_keys", true)?;
    }
    conn.busy_timeout(std::time::Duration::from_millis(5000))?;
    Ok(())
}

pub(crate) fn run_migrations(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL DEFAULT '', applied_at TEXT NOT NULL);",
    )?;
    let current_max: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |r| r.get(0),
    )?;
    for (version, name, sql) in MIGRATIONS {
        if *version > current_max {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
                params![version, name, now_iso8601()],
            )?;
            tx.commit()?;
        }
    }
    Ok(())
}
