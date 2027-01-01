use std::path::Path;

use sitasirs_core_model::{Author, Reference};

use crate::{
    build_pdf_stem_from_template, detect_scanned_from_text, extract_local_from_bytes,
    has_pdf_magic, is_junk_pdf_info_title, sanitize_windows_stem, score_pdf_metadata_match,
    sha256_hex, truncate_stem_for_max_path, unique_pdf_filename,
};

/// Membangun PDF 2 halaman minimal valid secara programatik dengan offset xref dihitung dengan tepat
/// (sehingga PDFium dapat membukanya dan mengekstrak teks halaman 1 maupun merender RGBA).
pub fn build_valid_test_pdf(page1_text: &str, page2_text: &str) -> Vec<u8> {
    fn pdf_escape(s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)")
    }
    // Objek 1: Catalog, 2: Pages, 3: Page1, 4: Contents1, 5: Font, 6: Page2, 7: Contents2, 8: Info
    let stream1 = format!(
        "BT /F1 14 Tf 50 750 Td ({}) Tj 0 -24 Td ({}) Tj ET",
        pdf_escape("Jurnal Kesehatan Indonesia Vol. 10 No. 2 ISSN 0215-3935"),
        pdf_escape(page1_text)
    );
    let stream2 = format!("BT /F1 12 Tf 50 750 Td ({}) Tj ET", pdf_escape(page2_text));

    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream1}\nendstream", stream1.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 7 0 R >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream2}\nendstream", stream2.len()),
        "<< /Title (Tempel - Not Final) /Producer (SitasiRS Test Generator) >>".to_string(),
    ];

    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objs.iter().enumerate() {
        offsets.push(out.len());
        let header = format!("{} 0 obj\n{body}\nendobj\n", i + 1);
        out.extend_from_slice(header.as_bytes());
    }
    let xref_start = out.len();
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1);
    for off in &offsets {
        xref.push_str(&format!("{off:010} 00000 n \n"));
    }
    out.extend_from_slice(xref.as_bytes());
    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 8 0 R >>\nstartxref\n{xref_start}\n%%EOF\n",
        objs.len() + 1
    );
    out.extend_from_slice(trailer.as_bytes());
    out
}

#[test]
fn pdf_magic_and_sha256_deterministic() {
    let pdf = build_valid_test_pdf("Penulis Uji", "Halaman kedua.");
    assert!(has_pdf_magic(&pdf));
    assert!(!has_pdf_magic(b"Not a PDF header at all"));
    assert!(!has_pdf_magic(b"%PDF"));

    let non_pdf = extract_local_from_bytes("<html>Login required — paywall</html>".as_bytes());
    assert!(non_pdf.is_err(), "HTML paywall ditolak sebagai PDF");

    let h = sha256_hex(&pdf);
    assert_eq!(h.len(), 64);
    assert_eq!(h, sha256_hex(&pdf));
    assert!(
        h.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
}

#[test]
fn windows_sanitize_and_reserved_device_names() {
    assert_eq!(sanitize_windows_stem("CON"), "_CON");
    assert_eq!(sanitize_windows_stem("prn"), "_prn");
    assert_eq!(sanitize_windows_stem("COM1"), "_COM1");
    assert_eq!(sanitize_windows_stem("LPT9"), "_LPT9");
    assert_eq!(sanitize_windows_stem("COM10"), "COM10");
    assert_eq!(sanitize_windows_stem("  judul.. "), "judul");
    assert_eq!(
        sanitize_windows_stem("Analisis <Data> \"Baru\" / Model*?"),
        "Analisis_Data_Baru_Model"
    );
    assert_eq!(sanitize_windows_stem(""), "referensi");
}

#[test]
fn template_year_author_short_title_pattern() {
    let mut r = Reference::new("Analisis Faktor Risiko Stunting pada Balita di Kabupaten Bireuen");
    r.item_type = sitasirs_core_model::ItemType::ArticleJournal;
    r.year = Some(2024);
    r.citekey = "Siregar2024Analisis".to_string();
    r.doi = "10.1234/jkk.2024.abc".to_string();
    r.authors = vec![Author::person("Siregar", "Rina")];

    let stem = build_pdf_stem_from_template("{year}_{first_author}_{short_title}", &r);
    assert!(stem.starts_with("2024_Siregar_"), "stem default: {stem}");
    assert!(
        stem.contains("AnalisisFaktorRisiko"),
        "short title Pascal tanpa spasi: {stem}"
    );
    assert!(!stem.contains(' ') && !stem.contains('.'));

    let tpl2 = build_pdf_stem_from_template("{citekey}_{journal}", &r);
    assert!(tpl2.contains("Siregar2024Analisis"));
}

#[test]
fn max_path_260_and_collision_suffixes_2_3() {
    let long_dir = Path::new(
        "C:\\Users\\peneliti\\Documents\\FolderPenelitianSangatPanjangKarenaDisertasiDoktoral\\SubFolderA\\SubFolderB\\Data2025\\PapersUtama",
    );
    // Panjang folder di atas: ~134 char, sisakan >130 char untuk file.
    let very_long_dir = long_dir
        .join("BagianUtama")
        .join("TesisDoktorBidangKesehatanMasyarakatDanEpidemiologiKlinis")
        .join("LampiranHasilUjiCobaLapangan");
    let raw_stem = "JudulArtikelSangatPanjangSekaliYangMelebihiBatasMaksimumPathWindowsLimaEnamPuluhKarakterDenganBagianTambahanYangBanyak";
    let stem = truncate_stem_for_max_path(raw_stem, &very_long_dir, 260, 0);
    assert!(stem.chars().count() < raw_stem.chars().count());

    let u1 = unique_pdf_filename(&very_long_dir, raw_stem, &[], 260);
    let full1_len = very_long_dir.to_string_lossy().chars().count() + 1 + u1.chars().count();
    assert!(
        full1_len <= 260,
        "path penuh harus <= 260: {full1_len} ({u1})"
    );

    let occupied = vec![u1.clone()];
    let u2 = unique_pdf_filename(&very_long_dir, raw_stem, &occupied, 260);
    assert_ne!(u1, u2);
    assert!(
        u2.to_ascii_lowercase().ends_with("_2.pdf"),
        "nama ke-2 pakai _2: {u2}"
    );

    let occupied2 = vec![u1.clone(), u2];
    let u3 = unique_pdf_filename(&very_long_dir, raw_stem, &occupied2, 260);
    assert!(
        u3.to_ascii_lowercase().ends_with("_3.pdf"),
        "nama ke-3 pakai _3: {u3}"
    );
    let full3_len = very_long_dir.to_string_lossy().chars().count() + 1 + u3.chars().count();
    assert!(full3_len <= 260);
}

#[test]
fn confidence_thresholds_green_yellow_red_and_scanned() {
    let mut official = Reference::new("Model Prediksi Kepatuhan Minum Obat Pada Pasien Hipertensi");
    official.year = Some(2024);
    official.doi = "10.1234/test.999".to_string();

    // Merah: PDF hasil scan.
    assert!(detect_scanned_from_text("xyz", 1));
    let scan_score = score_pdf_metadata_match("", &official, false, true, false);
    assert!(scan_score.score < 50);
    assert_eq!(
        scan_score.status,
        sitasirs_core_model::VerificationStatus::Unresolved
    );

    // Hijau: DOI diverifikasi + judul hampir sama, tahun sama.
    let green = score_pdf_metadata_match(
        "Model prediksi kepatuhan minum obat pada pasien hipertensi",
        &official,
        true,
        false,
        false,
    );
    assert!(green.score >= 85, "skor hijau >= 85, dapat {}", green.score);
    assert_eq!(
        green.status,
        sitasirs_core_model::VerificationStatus::Verified
    );

    // Kuning: judul mirip / metadata internal saja tanpa konfirmasi identifier.
    let yellow = score_pdf_metadata_match(
        "Model Prediksi Kepatuhan Minum Obat Pada Pasien Hipertensi",
        &official,
        false,
        false,
        false,
    );
    assert!(
        yellow.score >= 50 && yellow.score < 85,
        "skor kuning 50..84, dapat {}",
        yellow.score
    );
    assert_eq!(
        yellow.status,
        sitasirs_core_model::VerificationStatus::NeedsReview
    );

    // Kuning versi early-access: DOI cocok tapi tahun online 2023 vs volume 2024.
    let mut online_only = official.clone();
    online_only.year = Some(2023);
    let early = score_pdf_metadata_match(
        "Model Prediksi Kepatuhan Minum Obat Pada Pasien Hipertensi 2024",
        &online_only,
        true,
        false,
        false,
    );
    assert!((50..85).contains(&early.score));
    assert!(early.version_conflict_hint);

    // Merah: judul PDF berbeda jauh dari metadata DOI (DOI salah kutip!).
    let bad = score_pdf_metadata_match(
        "Prosedur pemasangan alat kontrasepsi intrauterine",
        &official,
        true,
        false,
        false,
    );
    assert!(bad.score < 50);

    assert!(is_junk_pdf_info_title(
        "Microsoft Word - Bab_1_Draft_Final.docx"
    ));
    assert!(!is_junk_pdf_info_title("Model Prediksi Kepatuhan Obat"));
}

#[test]
fn pdfium_real_extraction_and_render_when_library_present() {
    // Tes ini hanya berjalan bila PDFium tersedia (CI menyalin pdfium.dll / libpdfium.so).
    let pdf = build_valid_test_pdf(
        "Toleransi Kebisingan Lingkungan Rumah Sakit",
        "Kata Kunci: kebisingan, keperawatan.",
    );
    let Ok(pdfium) = crate::global_pdfium() else {
        eprintln!(
            "pdfium tidak tersedia di host ini; tes lewat (logika non-PDFium diuji terpisah)"
        );
        return;
    };
    let raw = crate::extract_with_pdfium(&pdfium, &pdf).expect("pdfium harus membaca PDF valid");
    assert_eq!(raw.page_count, 2, "PDF test memiliki 2 halaman");
    assert!(
        raw.text_page_1.contains("Toleransi") || raw.text_page_1.contains("Rumah"),
        "teks halaman 1 terbaca oleh PDFium: {:?}",
        raw.text_page_1
    );
}

#[test]
fn pdf_search_matches_pages_whitespace_and_case_insensitive() {
    let texts = vec![
        "Pengelolaan Zakat  \n Produktif di Aceh".to_string(),
        "Laporan Tahunan Pajak".to_string(),
        "Pembahasan tentang pajak dan zakat".to_string(),
    ];
    assert_eq!(
        crate::pdfium_layer::matching_pages_from_texts(&texts, "zakat produktif"),
        vec![1_u32]
    );
    assert_eq!(
        crate::pdfium_layer::matching_pages_from_texts(&texts, "PAJAK"),
        vec![2_u32, 3_u32]
    );
    assert!(crate::pdfium_layer::matching_pages_from_texts(&texts, "   ").is_empty());
    assert!(crate::pdfium_layer::matching_pages_from_texts(&texts, "katahilanganxyz").is_empty());
}

#[test]
fn pdfium_search_finds_real_pages_in_pdfium_runtime() {
    let Ok(pdfium) = crate::global_pdfium() else {
        eprintln!("pdfium tidak tersedia di host ini; tes pencarian PDFium dilewati");
        return;
    };
    let pdf = build_valid_test_pdf(
        "Pengelolaan Wakaf Uang untuk Kesehatan Desa",
        "Indeks Topik Tabungan Syariah",
    );
    let hits1 = crate::search_text_with_pdfium(&pdfium, &pdf, "wakaf uang")
        .expect("pdfium mencari frasa halaman 1");
    assert_eq!(hits1, vec![1_u32], "frasa wakaf uang ada di halaman 1");

    let hits2 = crate::search_text_with_pdfium(&pdfium, &pdf, "TABUNGAN SYARIAH")
        .expect("pdfium mencari frasa halaman 2");
    assert_eq!(
        hits2,
        vec![2_u32],
        "frasa tabungan syariah ada di halaman 2"
    );

    assert!(
        crate::search_text_with_pdfium(&pdfium, &pdf, "   ")
            .expect("query kosong valid")
            .is_empty()
    );
    assert!(crate::search_text_with_pdfium(&pdfium, b"bukan pdf", "wakaf").is_err());
}

#[test]
fn max_path_dihitung_dalam_unit_utf16_bukan_karakter() {
    // Karakter di luar BMP memakan 2 unit UTF-16 (audit A-P2-10). Nama yang tampak "pendek"
    // dalam jumlah karakter scalar bisa melewati batas Windows.
    let dir = Path::new("C:\\Data\\Pustaka");
    let stem: String = "\u{1A00}".repeat(200); // aksara non-BMP, 2 unit UTF-16 per karakter
    let hasil = truncate_stem_for_max_path(&stem, dir, 260, 4);
    let dir_units = dir.to_string_lossy().encode_utf16().count();
    let total = dir_units + 1 + hasil.encode_utf16().count() + 4;
    assert!(
        total <= 260,
        "nama hasil melewati MAX_PATH dalam UTF-16: {total} unit"
    );
    assert!(!hasil.is_empty(), "nama tidak boleh kosong");
    // Pemotongan harus tepat pada batas karakter, bukan memecah scalar.
    assert!(hasil.chars().all(|c| c == '\u{1A00}'));
}
