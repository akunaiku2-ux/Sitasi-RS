//! Pratinjau & eksekusi *Smart Duplicate Merger* secara non-destruktif via `LibraryDb::merge_references`:
//! referensi `merge_id` dipindahkan ke Trash (`is_trashed = 1`, tidak dihapus permanen dan tidak menghapus file PDF),
//! seluruh tag/koleksi/catatan/lampiran digabung ke `keep_id`, dan aksi dapat di-*Undo* (`db.undo()`).

use sitasirs_storage::LibraryDb;

use crate::AuditError;

#[derive(Debug, Clone, PartialEq)]
pub struct MergeSuggestion {
    pub keep_id: String,
    pub merge_id: String,
    pub keep_title: String,
    pub merge_title: String,
    pub reason: String,
    pub fields_enriched_from_other: Vec<String>,
}

/// Mengambil pasangan duplikat yang sudah dihitung oleh `storage::LibraryDb::find_duplicate_pairs`
/// (DOI identik, hash PDF identik, atau kemiripan judul + tahun + penulis) dan menjelaskan field apa saja yang
/// akan diperkaya dari entri lain (`merge_id` → `keep_id`).
pub fn preview_duplicate_merges(db: &LibraryDb) -> Result<Vec<MergeSuggestion>, AuditError> {
    let pairs = db.find_duplicate_pairs()?;
    Ok(pairs
        .into_iter()
        .map(|p| {
            let mut enriched = Vec::new();
            if p.a.abstract_text.trim().is_empty() && !p.b.abstract_text.trim().is_empty() {
                enriched.push("Abstrak".to_string());
            }
            if p.a.doi.trim().is_empty() && !p.b.doi.trim().is_empty() {
                enriched.push("DOI".to_string());
            }
            if p.a.container_title.trim().is_empty() && !p.b.container_title.trim().is_empty() {
                enriched.push("Jurnal / Sumber".to_string());
            }
            if p.a.volume.trim().is_empty() && !p.b.volume.trim().is_empty() {
                enriched.push("Volume".to_string());
            }
            if p.a.pages.trim().is_empty() && !p.b.pages.trim().is_empty() {
                enriched.push("Halaman".to_string());
            }
            for tag in &p.b.tags {
                if !p.a.tags.contains(tag) {
                    enriched.push(format!("Tag '{tag}'"));
                }
            }
            if enriched.is_empty() {
                enriched.push("Relasi koleksi & catatan/lampiran (dari item duplikat)".to_string());
            }
            MergeSuggestion {
                keep_id: p.a.id.clone(),
                merge_id: p.b.id.clone(),
                keep_title: p.a.title.clone(),
                merge_title: p.b.title.clone(),
                reason: p.reason,
                fields_enriched_from_other: enriched,
            }
        })
        .collect())
}

/// Menjalankan penggabungan non-destruktif satu pasangan (sudah tercatat sebagai satu langkah Undo di `LibraryDb`).
pub fn execute_merge(db: &mut LibraryDb, keep_id: &str, merge_id: &str) -> Result<(), AuditError> {
    db.merge_references(keep_id, merge_id)?;
    Ok(())
}
