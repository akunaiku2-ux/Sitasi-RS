//! Katalog 10.876 gaya CSL dari repositori resmi (`assets/csl-catalog.json`).
//!
//! Sebelum ini berkas katalog hanya "ada" tanpa satu pun rujukan kode sehingga klaim di
//! `docs/STATE.md`/`DECISIONS.md`/`ARCHITECTURE.md` tidak dapat dibuktikan (audit `A-P3-01`).
//! Modul ini menyambungkannya: katalog di-parse sekali (lazy) lalu dapat dicari dari UI,
//! sehingga pengguna tahu gaya mana yang sudah *bundled* dan mana yang perlu menyediakan
//! berkas `.csl` sendiri di folder `csl_styles`.

use std::sync::OnceLock;

/// Satu entri katalog gaya CSL.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct CatalogEntry {
    /// Pengenal gaya (nama berkas tanpa `.csl`), mis. `apa`.
    pub id: String,
    /// Judul manusiawi, mis. `American Psychological Association 7th edition`.
    pub title: String,
    /// Lokasi relatif di repositori CSL (`dependent/...` atau `independent/...`).
    #[serde(default)]
    pub path: String,
    /// Gaya induk untuk gaya *dependent*.
    #[serde(default)]
    pub parent: Option<String>,
    /// Format sitasi yang dilaporkan katalog (`numeric`, `author-date`, …).
    #[serde(default)]
    pub format: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct CatalogFile {
    total_count: usize,
    bundled_styles: Vec<String>,
    entries: Vec<CatalogEntry>,
}

fn data() -> Option<&'static CatalogFile> {
    static CACHE: OnceLock<Option<CatalogFile>> = OnceLock::new();
    CACHE
        .get_or_init(|| serde_json::from_str(include_str!("../../../assets/csl-catalog.json")).ok())
        .as_ref()
}

/// Jumlah entri katalog (0 bila aset gagal di-parse — tidak pernah panik).
pub fn catalog_len() -> usize {
    data().map(|d| d.entries.len()).unwrap_or(0)
}

/// Jumlah entri yang **dideklarasikan** berkas katalog (`total_count`).
///
/// Dipakai uji konsistensi: berkas rusak/terpotong membuat angka ini tidak sama dengan
/// `catalog_len()` sehingga tidak lolos diam-diam.
pub fn catalog_declared_len() -> usize {
    data().map(|d| d.total_count).unwrap_or(0)
}

/// Jumlah gaya yang benar-benar disertakan di dalam biner (folder `assets/csl`).
pub fn bundled_len() -> usize {
    data().map(|d| d.bundled_styles.len()).unwrap_or(0)
}

/// Apakah `style_id` sudah tersedia tanpa unduhan tambahan.
pub fn is_bundled(style_id: &str) -> bool {
    data()
        .map(|d| {
            d.bundled_styles
                .iter()
                .any(|s| s.eq_ignore_ascii_case(style_id))
        })
        .unwrap_or(false)
}

/// Pencarian katalog yang deterministik dan murah.
///
/// Urutan hasil: kecocokan `id` persis → awalan `title`/`id` → kecocokan substring, lalu urut
/// abjad `title`. `query` kosong mengembalikan daftar kosong (tidak pernah memuntahkan 10.876
/// baris ke UI).
pub fn search_catalog(query: &str, limit: usize) -> Vec<CatalogEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let Some(d) = data() else {
        return Vec::new();
    };
    let mut exact: Vec<(u8, &CatalogEntry)> = Vec::new();
    for e in &d.entries {
        let id_l = e.id.to_lowercase();
        let title_l = e.title.to_lowercase();
        let rank = if id_l == q {
            0
        } else if id_l.starts_with(&q) || title_l.starts_with(&q) {
            1
        } else if id_l.contains(&q) || title_l.contains(&q) {
            2
        } else {
            continue;
        };
        exact.push((rank, e));
    }
    exact.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.title.to_lowercase().cmp(&b.1.title.to_lowercase()))
            .then_with(|| a.1.id.cmp(&b.1.id))
    });
    exact
        .into_iter()
        .take(limit)
        .map(|(_, e)| e.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn katalog_terbaca_dan_konsisten() {
        assert_eq!(
            catalog_len(),
            catalog_declared_len(),
            "jumlah entri harus sama dengan total_count pada berkas"
        );
        assert!(
            catalog_len() > 10_000,
            "katalog harus memuat ribuan gaya, dapat {}",
            catalog_len()
        );
        assert_eq!(bundled_len(), 9, "sembilan gaya bawaan di biner");
        assert!(is_bundled("apa"), "apa termasuk gaya bawaan");
        assert!(is_bundled("APA"), "pencocokan tidak sensitif huruf");
        assert!(
            !is_bundled("gaya-yang-tidak-ada"),
            "gaya asing bukan bawaan"
        );
    }

    #[test]
    fn pencarian_katalog_terurut_dan_terbatas() {
        let hasil = search_catalog("apa", 5);
        assert_eq!(hasil.len(), 5, "limit dihormati");
        assert_eq!(hasil[0].id, "apa", "kecocokan id persis berada di depan");
        assert!(
            hasil
                .iter()
                .all(|e| e.id.to_lowercase().contains("apa")
                    || e.title.to_lowercase().contains("apa")),
            "semua hasil cocok dengan kueri"
        );
        assert!(search_catalog("", 5).is_empty(), "kueri kosong = kosong");
        assert!(search_catalog("   ", 5).is_empty(), "kueri spasi = kosong");
        assert!(search_catalog("zzzz-tidak-ada", 5).is_empty());
    }

    #[test]
    fn entri_katalog_memuat_metadata_lengkap() {
        let hasil = search_catalog("ieee", 3);
        let ieee = hasil.iter().find(|e| e.id == "ieee").expect("ieee ada");
        assert!(!ieee.title.is_empty());
        assert!(ieee.format.is_some(), "format sitasi tercatat");
    }
}
