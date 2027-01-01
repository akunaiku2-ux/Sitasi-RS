//! Pesan status & toast yang **berparameter** dan sadar-bahasa.
//!
//! `i18n::tr` hanya dapat menerjemahkan frasa tetap; pesan status menyisipkan nilai (jumlah
//! referensi, nama berkas, galat) sehingga pola `format!("Sitasi {} referensi …")` selalu tampil
//! Bahasa Indonesia di mode Inggris (audit `U-P2-11`). Setiap bentuk pesan di sini punya
//! pasangan `id`/`en` yang utuh sehingga interpolasi tetap benar di kedua bahasa.

use sitasirs_core_model::UiLanguage;

fn id_en(lang: UiLanguage, id: String, en: String) -> String {
    match lang {
        UiLanguage::Indonesian => id,
        UiLanguage::English => en,
    }
}

/// Label aksi yang disimpan di `undo_log` (Bahasa Indonesia) diterjemahkan saat ditampilkan.
///
/// Label ditulis oleh lapisan storage; menerjemahkannya di sini membuat riwayat Undo/Redo ikut
/// berbahasa Inggris tanpa mengubah isi basis data (audit `U-P2-11`).
pub fn label_aksi(lang: UiLanguage, label: &str) -> String {
    if lang == UiLanguage::Indonesian {
        return label.to_string();
    }
    let en = match label {
        "Simpan referensi" => "Save reference",
        "Simpan referensi massal" => "Bulk save references",
        "Pindah relasi koleksi" => "Move collection relations",
        "Ubah tag" => "Change tags",
        "Ubah status baca" => "Change reading status",
        "Perbarui status retraksi" => "Update retraction status",
        "Pindahkan ke Trash" => "Move to Trash",
        "Pulihkan dari Trash" => "Restore from Trash",
        "Terima verifikasi massal" => "Bulk accept verification",
        "Kosongkan Sampah" => "Empty Trash",
        "Hapus permanen" => "Delete permanently",
        "Gabungkan duplikat" => "Merge duplicates",
        other => other,
    };
    en.to_string()
}

pub fn koleksi_dihapus(lang: UiLanguage, nama: &str) -> String {
    id_en(
        lang,
        format!("Koleksi '{nama}' dihapus. Semua referensi di dalamnya tetap aman di pustaka."),
        format!("Collection '{nama}' deleted. All references inside remain safe in the library."),
    )
}

pub fn sitasi_disalin(lang: UiLanguage, n: usize, gaya: &str) -> String {
    id_en(
        lang,
        format!("Sitasi {n} referensi (gaya {gaya}) disalin ke papan klip."),
        format!("Citation of {n} references (style {gaya}) copied to clipboard."),
    )
}

pub fn ekspor_berhasil(lang: UiLanguage, n: usize, format: &str) -> String {
    id_en(
        lang,
        format!("Berhasil mengekspor {n} referensi ({format}). Berkas tersimpan."),
        format!("Exported {n} references ({format}) successfully. File saved."),
    )
}

pub fn ekspor_ke_berkas(lang: UiLanguage, n: usize, path: &str, format: &str) -> String {
    id_en(
        lang,
        format!("Ekspor berhasil: {n} referensi tersimpan ke {path} ({format})."),
        format!("Export succeeded: {n} references saved to {path} ({format})."),
    )
}

pub fn cadangan_disimpan(lang: UiLanguage, path: &str) -> String {
    id_en(
        lang,
        format!("Cadangan pustaka berhasil disimpan ke {path}"),
        format!("Library backup saved to {path}"),
    )
}

pub fn cadangan_dipulihkan(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(
            "Pemulihan cadangan selesai: {n} entri dipulihkan/digabungkan ke pustaka (tanpa menghapus data lama)."
        ),
        format!(
            "Backup restore finished: {n} entries restored/merged into the library (no existing data removed)."
        ),
    )
}

pub fn pdf_masuk_antrean(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(
            "{n} PDF masuk antrean. SitasiRS menganalisis satu per satu agar Anda dapat meninjau metadata-nya."
        ),
        format!(
            "{n} PDFs queued. SitasiRS analyses them one at a time so you can review the metadata."
        ),
    )
}

pub fn berkas_dilewati(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(
            "{n} berkas dilewati (format tidak dikenal). Dukung: .pdf, .bib, .ris, .enw, .nbib, .json, .yml, .yaml."
        ),
        format!(
            "{n} files skipped (unknown format). Supported: .pdf, .bib, .ris, .enw, .nbib, .json, .yml, .yaml."
        ),
    )
}

pub fn sitasi_word(lang: UiLanguage, n: usize, sitasi: &str) -> String {
    id_en(
        lang,
        format!("Sitasi {n} referensi berhasil dimasukkan ke dokumen Word: {sitasi}"),
        format!("Inserted citations for {n} references into the Word document: {sitasi}"),
    )
}

pub fn sisip_word_gagal(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!(
            "Sisip ke Word gagal: {e} — pastikan Microsoft Word sedang terbuka dan kursor berada di dokumen."
        ),
        format!(
            "Insert into Word failed: {e} — make sure Microsoft Word is open and the cursor is in a document."
        ),
    )
}

pub fn word_diperbarui(lang: UiLanguage, sitasi: usize, pustaka: usize, gaya: &str) -> String {
    id_en(
        lang,
        format!("Word diperbarui: {sitasi} sitasi & daftar pustaka {pustaka} entri (gaya {gaya})."),
        format!(
            "Word updated: {sitasi} citations & a bibliography of {pustaka} entries (style {gaya})."
        ),
    )
}

pub fn refresh_word_gagal(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!("Refresh Word gagal: {e} — buka Microsoft Word terlebih dahulu."),
        format!("Word refresh failed: {e} — open Microsoft Word first."),
    )
}

pub fn pindah_ke_sampah(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!("{n} referensi dipindah ke Sampah (dapat dipulihkan lewat menu Sampah)."),
        format!("{n} references moved to Trash (restorable from the Trash menu)."),
    )
}

pub fn sampah_dikosongkan(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!("Sampah dikosongkan ({n} referensi dihapus permanen)."),
        format!("Trash emptied ({n} references permanently deleted)."),
    )
}

pub fn dikeluarkan_dari_koleksi(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(
            "{n} referensi dikeluarkan dari koleksi ini. Item tetap tersimpan di pustaka (Semua Referensi)."
        ),
        format!(
            "{n} references removed from this collection. Items stay in the library (All References)."
        ),
    )
}

pub fn ditambahkan_ke_koleksi(lang: UiLanguage, nama: &str) -> String {
    id_en(
        lang,
        format!("Referensi ditambahkan ke koleksi '{nama}' (item lama tidak digandakan)."),
        format!("References added to collection '{nama}' (existing items not duplicated)."),
    )
}

pub fn undo(lang: UiLanguage, label: &str) -> String {
    let terjemahan = label_aksi(lang, label);
    id_en(
        lang,
        format!("Undo: {terjemahan}"),
        format!("Undo: {terjemahan}"),
    )
}

pub fn redo(lang: UiLanguage, label: &str) -> String {
    let terjemahan = label_aksi(lang, label);
    id_en(
        lang,
        format!("Redo: {terjemahan}"),
        format!("Redo: {terjemahan}"),
    )
}

pub fn tag_gagal_diperbarui(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!("Metadata tersimpan, tetapi tag gagal diperbarui: {e}"),
        format!("Metadata saved, but tags failed to update: {e}"),
    )
}

pub fn tag_gagal_disimpan(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!("Referensi tersimpan, tetapi tag gagal disimpan: {e}"),
        format!("Reference saved, but tags failed to save: {e}"),
    )
}

pub fn koleksi_gagal_disimpan(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!("Referensi tersimpan, tetapi gagal masuk koleksi: {e}"),
        format!("Reference saved, but adding to the collection failed: {e}"),
    )
}

/// Potongan yang ditempel setelah pesan lain; mempertahankan spasi awal agar tidak menempel.
pub fn pdf_dinamai_ulang(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(" {n} nama file PDF disesuaikan dengan template."),
        format!(" {n} PDF file names adjusted to the template."),
    )
}

pub fn gagal_masuk_koleksi_akhir(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!(" (Gagal memasukkan ke koleksi: {e})"),
        format!(" (Failed to add to the collection: {e})"),
    )
}

pub fn gagal_renama_pdf(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!(" (Gagal ganti nama PDF otomatis: {e})"),
        format!(" (Automatic PDF rename failed: {e})"),
    )
}

pub fn pdf_gagal_ditautkan(lang: UiLanguage, e: &str) -> String {
    id_en(
        lang,
        format!("PDF terunduh namun gagal ditautkan: {e}"),
        format!("PDF downloaded but linking failed: {e}"),
    )
}

pub fn buka_pdf(lang: UiLanguage, judul: &str, halaman: u32) -> String {
    id_en(
        lang,
        format!("Membuka PDF: {judul} ({halaman} halaman)"),
        format!("Opening PDF: {judul} ({halaman} pages)"),
    )
}

pub fn ambil_metadata(lang: UiLanguage, kueri: &str) -> String {
    id_en(
        lang,
        format!(
            "Mengambil metadata untuk '{kueri}' dari Crossref/DataCite/OpenAlex... (latar belakang)"
        ),
        format!("Fetching metadata for '{kueri}' from Crossref/DataCite/OpenAlex... (background)"),
    )
}

pub fn analisis_pdf(lang: UiLanguage, path: &str) -> String {
    id_en(
        lang,
        format!("Menganalisis PDF {path} secara lokal & memverifikasi metadata online..."),
        format!("Analysing PDF {path} locally & verifying metadata online..."),
    )
}

pub fn duplikat_ditemukan(lang: UiLanguage, n: usize) -> String {
    id_en(
        lang,
        format!(
            "Ditemukan {n} pasangan duplikat. Silakan tinjau di jendela Smart Duplicate Merger."
        ),
        format!(
            "Found {n} duplicate pairs. Please review them in the Smart Duplicate Merger window."
        ),
    )
}

pub fn doi_sudah_ada(lang: UiLanguage, kueri: &str) -> String {
    id_en(
        lang,
        format!("DOI '{kueri}' sudah ada di pustaka — item dibuka."),
        format!("DOI '{kueri}' is already in the library — item opened."),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pesan_berparameter_berbeda_antara_id_dan_en() {
        let id = koleksi_dihapus(UiLanguage::Indonesian, "Skripsi");
        let en = koleksi_dihapus(UiLanguage::English, "Skripsi");
        assert_ne!(id, en, "pesan harus diterjemahkan di mode Inggris");
        assert!(
            id.contains("Skripsi") && en.contains("Skripsi"),
            "nilai tetap disisipkan"
        );
        assert!(
            !en.contains("dihapus"),
            "pesan Inggris tidak boleh menyisakan kata Indonesia: {en}"
        );
    }

    #[test]
    fn label_aksi_dari_basis_data_diterjemahkan() {
        assert_eq!(
            label_aksi(UiLanguage::English, "Pindahkan ke Trash"),
            "Move to Trash"
        );
        assert_eq!(
            label_aksi(UiLanguage::Indonesian, "Pindahkan ke Trash"),
            "Pindahkan ke Trash"
        );
        // Label tak dikenal dibiarkan apa adanya (tidak pernah hilang).
        assert_eq!(label_aksi(UiLanguage::English, "Aksi Lain"), "Aksi Lain");
    }

    #[test]
    fn spasi_awal_potongan_pesan_dipertahankan() {
        assert!(pdf_dinamai_ulang(UiLanguage::English, 2).starts_with(' '));
        assert!(gagal_renama_pdf(UiLanguage::English, "x").starts_with(' '));
    }

    /// Seluruh pesan status berparameter harus berbahasa Inggris penuh di mode `English`
    /// (audit `U-P2-11`).
    #[test]
    fn semua_pesan_inggris_bebas_kata_indonesia() {
        let en = UiLanguage::English;
        let kandidat = [
            koleksi_dihapus(en, "X"),
            sitasi_disalin(en, 2, "APA"),
            ekspor_berhasil(en, 2, "BibTeX"),
            ekspor_ke_berkas(en, 2, "C:/keluaran.bib", "BibTeX"),
            cadangan_disimpan(en, "C:/cadangan.json"),
            cadangan_dipulihkan(en, 4),
            pdf_masuk_antrean(en, 3),
            berkas_dilewati(en, 2),
            sitasi_word(en, 2, "(Sari, 2024)"),
            sisip_word_gagal(en, "RPC_E_CALL_REJECTED"),
            word_diperbarui(en, 2, 5, "APA"),
            refresh_word_gagal(en, "timeout"),
            pindah_ke_sampah(en, 5),
            sampah_dikosongkan(en, 5),
            dikeluarkan_dari_koleksi(en, 5),
            ditambahkan_ke_koleksi(en, "Skripsi"),
            undo(en, "Pindahkan ke Trash"),
            redo(en, "Pindahkan ke Trash"),
            tag_gagal_diperbarui(en, "db"),
            tag_gagal_disimpan(en, "db"),
            koleksi_gagal_disimpan(en, "db"),
            pdf_dinamai_ulang(en, 2),
            gagal_masuk_koleksi_akhir(en, "db"),
            gagal_renama_pdf(en, "db"),
            pdf_gagal_ditautkan(en, "db"),
            buka_pdf(en, "Judul", 12),
            ambil_metadata(en, "10.1000/x"),
            analisis_pdf(en, "C:/a.pdf"),
            duplikat_ditemukan(en, 3),
            doi_sudah_ada(en, "10.1000/x"),
        ];
        let terlarang = [
            "dihapus",
            "tersimpan",
            "berkas",
            "referensi",
            "halaman",
            "antrean",
            "gagal",
            "berhasil",
            "pustaka",
            "koleksi",
            "disalin",
            "diunduh",
            "menunggu",
            "kotak masuk",
        ];
        for pesan in &kandidat {
            let kecil = pesan.to_lowercase();
            for kata in terlarang {
                assert!(
                    !kecil.contains(kata),
                    "pesan Inggris masih memuat kata Indonesia '{kata}': {pesan}"
                );
            }
        }
    }
}
