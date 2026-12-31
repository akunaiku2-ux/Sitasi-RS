use sitasirs_core_model::{Author, ItemType, Reference};

use crate::{
    BUNDLED_STYLE_SPECS, CitationInput, CslEngine, ParagraphFormatSpec, RichSpan,
    list_available_styles, runs_to_ooxml, spans_to_ooxml_paragraph, spans_to_rtf,
};

fn sample_journal(id: &str, title: &str, year: i32) -> Reference {
    let mut r = Reference::new(title);
    r.id = id.to_string();
    r.citekey = format!("ck_{id}");
    r.item_type = ItemType::ArticleJournal;
    r.year = Some(year);
    r.month = Some(5);
    r.day = Some(10);
    r.container_title = "Jurnal Kesehatan Aceh".to_string();
    r.volume = "12".to_string();
    r.issue = "2".to_string();
    r.pages = "105-118".to_string();
    r.doi = format!("10.12345/jka.{id}");
    r.authors.push(Author::person("Masroni", "Ahmad"));
    r.authors.push(Author::person("Siregar", "Rina"));
    r.authors.push(Author::person("Hakim", "Budi"));
    r
}

#[test]
fn all_bundled_styles_parse_cleanly() {
    assert_eq!(BUNDLED_STYLE_SPECS.len(), 9);
    for (id, label, xml) in BUNDLED_STYLE_SPECS {
        let eng = CslEngine::from_xml(id, xml, "id-ID")
            .unwrap_or_else(|e| panic!("gaya bawaan {label} ({id}) harus valid: {e}"));
        assert_eq!(eng.style_id(), *id);
        assert!(!eng.style_title().is_empty());
    }
}

#[test]
fn apa_locale_toggle_dkk_vs_et_al() {
    let r = sample_journal("l1", "Pencegahan Infeksi Nosokomial di Rumah Sakit", 2024);
    let apa_id = CslEngine::load("apa", None, "id-ID").expect("load apa id");
    let id_cite = apa_id.format_single_in_text(&r).expect("cite id");
    assert!(
        id_cite.plain.contains("Masroni") && id_cite.plain.contains("dkk."),
        "ekspektasi dkk. pada locale id-ID, dapat: {}",
        id_cite.plain
    );

    let apa_en = apa_id.with_locale("en-US").expect("with locale en");
    assert_eq!(apa_en.locale_tag(), "en-US");
    let en_cite = apa_en.format_single_in_text(&r).expect("cite en");
    assert!(
        en_cite.plain.contains("Masroni") && en_cite.plain.contains("et al."),
        "ekspektasi et al. pada locale en-US, dapat: {}",
        en_cite.plain
    );
}

#[test]
fn ieee_first_appearance_numbering_and_citation_groups() {
    let mut ra = sample_journal("a1", "Algoritma Penjadwalan Perawat", 2021);
    ra.authors.truncate(1);
    let mut rb = sample_journal("b1", "Model Sistem Informasi Radiologi", 2022);
    rb.authors.truncate(1);
    rb.authors[0] = Author::person("Utama", "Sinta");

    let ieee = CslEngine::load("ieee", None, "en-US").expect("load ieee");
    // Pertama muncul rb (harus [1]), lalu ra ([2]), lalu rb lagi (harus tetap [1])!
    let groups = vec![
        vec![CitationInput::new(&rb)],
        vec![CitationInput::new(&ra)],
        vec![CitationInput::new(&rb), CitationInput::new(&ra)],
    ];
    let notes = vec![None, None, None];
    let cites = ieee
        .format_citations_in_order(&groups, &notes)
        .expect("render ieee citations");
    assert_eq!(cites.len(), 3);
    assert!(
        cites[0].plain.contains('1') && !cites[0].plain.contains('2'),
        "sitasi pertama seharusnya bernomor 1: {}",
        cites[0].plain
    );
    assert!(
        cites[1].plain.contains('2'),
        "sitasi kedua yang muncul seharusnya bernomor 2: {}",
        cites[1].plain
    );

    // Daftar pustaka IEEE: urutan muncul pertama rb lalu ra → rb dulu (first group = rb).
    let bib = ieee
        .format_bibliography(&[rb.clone(), ra.clone()])
        .expect("bibliography ieee");
    assert_eq!(bib.items.len(), 2);
    assert!(
        bib.items[0].plain.contains("Sistem Informasi Radiologi"),
        "item pertama mengikuti urutan kemunculan: {}",
        bib.items[0].plain
    );
    assert!(bib.items[0].plain.contains('['));
}

#[test]
fn apa_bibliography_italic_runs_and_hanging_indent_127cm() {
    let r = sample_journal("h1", "Pengelolaan Obat Kritis di Gudang Farmasi", 2023);
    let apa = CslEngine::load("apa.csl", None, "en-US").expect("apa");
    let bib = apa.format_bibliography(&[r]).expect("bib apa");
    assert!(bib.hanging_indent, "APA memakai hanging-indent");
    assert!((bib.paragraph_format.left_indent_pt - 36.0).abs() < 0.01);
    assert!((bib.paragraph_format.first_line_indent_pt + 36.0).abs() < 0.01);
    assert_eq!(bib.items.len(), 1);
    assert!(bib.items[0].plain.contains("Pengelolaan Obat Kritis"));
    assert!(
        bib.items[0]
            .spans
            .iter()
            .any(|s| s.italic && s.text.contains("Jurnal Kesehatan Aceh")),
        "nama jurnal harus italic dalam RichSpan: {:?}",
        bib.items[0].spans
    );

    let rtf = bib.to_rtf();
    assert!(rtf.starts_with("{\\rtf1"));
    assert!(
        rtf.contains("\\li720"),
        "hanging indent 36 pt = 720 twip: {rtf}"
    );
    assert!(rtf.contains("\\fi-720"), "FirstLineIndent = -36 pt: {rtf}");
    assert!(rtf.contains("\\i "), "ada perintah italic RTF");

    let paras = bib.to_ooxml_paragraphs();
    assert_eq!(paras.len(), 1);
    assert!(
        paras[0].contains("w:hanging=\"720\""),
        "OOXML hanging: {}",
        paras[0]
    );
    assert!(paras[0].contains("<w:i/>"), "OOXML italic run");
}

#[test]
fn disambiguation_same_author_year_2024a_2024b() {
    let mut r1 = sample_journal("d1", "Studi Audit Pencatatan Medis", 2024);
    r1.authors = vec![Author::person("Wibisono", "Bagas")];
    let mut r2 = sample_journal("d2", "Analisis Kepatuhan Identifikasi Pasien", 2024);
    r2.authors = vec![Author::person("Wibisono", "Bagas")];

    let apa = CslEngine::load("apa", None, "en-US").expect("apa");
    let bib = apa
        .format_bibliography(&[r1.clone(), r2.clone()])
        .expect("bib");
    let all = bib.plain_text();
    assert!(
        all.contains("2024a") && all.contains("2024b"),
        "disambiguasi tahun a/b harus muncul di bibliografi APA: {all}"
    );

    // Kedua referensi dikutip bersama dalam satu grup sitasi juga harus membawa 2024a dan 2024b.
    let c = apa
        .format_citation(&[CitationInput::new(&r1), CitationInput::new(&r2)])
        .expect("cite disambiguated");
    assert!(
        c.plain.contains("2024a") && c.plain.contains("2024b"),
        "disambiguasi dalam sitasi grup: {}",
        c.plain
    );
}

#[test]
fn suppress_author_narrative_locator_and_affixes() {
    let r = sample_journal("s1", "Keamanan Pasien Saat Pemasangan Infus", 2024);
    let apa = CslEngine::load("apa", None, "en-US").expect("apa");

    let mut input = CitationInput::new(&r);
    input.options.suppress_author = true;
    let suppress = apa.format_citation(&[input]).expect("suppress");
    assert!(
        suppress.plain.contains("2024") && !suppress.plain.contains("Masroni"),
        "suppress-author hanya menampilkan tahun: {}",
        suppress.plain
    );

    let narrative = apa.format_narrative(&r).expect("narrative");
    assert!(
        narrative.plain.contains("Masroni") && narrative.plain.contains("2024"),
        "naratif memuat penulis dan tahun: {}",
        narrative.plain
    );

    let mut loc_in = CitationInput::new(&r);
    loc_in.options.locator = Some("12–15".to_string());
    loc_in.options.locator_label = Some("page".to_string());
    loc_in.options.prefix = Some("Lihat juga ".to_string());
    loc_in.options.suffix = Some(", penekanan ditambahkan".to_string());
    let loc_cite = apa.format_citation(&[loc_in]).expect("locator cite");
    assert!(
        loc_cite.plain.contains("12"),
        "locator muncul: {}",
        loc_cite.plain
    );
    assert!(
        loc_cite.plain.contains("Lihat juga"),
        "prefix muncul: {}",
        loc_cite.plain
    );
    assert!(
        loc_cite.plain.contains("penekanan ditambahkan"),
        "suffix muncul: {}",
        loc_cite.plain
    );
}

#[test]
fn custom_csl_directory_and_invalid_xml_errors() {
    let tmp = std::env::temp_dir().join(format!(
        "sitasirs-csl-test-{}",
        sitasirs_core_model::generate_short_id()
    ));
    std::fs::create_dir_all(&tmp).expect("buat temp dir");
    let custom_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<style xmlns="http://purl.org/net/xbiblio/csl" class="in-text" version="1.0">
  <info>
    <title>Kampus Uji Custom</title>
    <id>http://example.org/styles/kampus-uji</id>
  </info>
  <citation>
    <layout prefix="(" suffix=")" delimiter="; ">
      <group delimiter=", ">
        <text variable="title"/>
        <date variable="issued"><date-part name="year"/></date>
      </group>
    </layout>
  </citation>
  <bibliography hanging-indent="true">
    <layout suffix=".">
      <text variable="title"/>
    </layout>
  </bibliography>
</style>"#;
    std::fs::write(tmp.join("kampus-uji.csl"), custom_xml).expect("tulis csl kustom");

    let eng =
        CslEngine::load("kampus-uji", Some(tmp.as_path()), "id-ID").expect("load kampus custom");
    let r = sample_journal("c1", "Judul Contoh Khusus Kampus", 2020);
    let cite = eng.format_single_in_text(&r).expect("format custom");
    assert!(
        cite.plain.contains("Judul Contoh Khusus Kampus"),
        "isi custom: {}",
        cite.plain
    );

    let all_styles = list_available_styles(Some(tmp.as_path()));
    assert!(
        all_styles
            .iter()
            .any(|s| s.id == "kampus-uji" && s.is_custom)
    );
    assert!(all_styles.len() >= 10);

    assert!(CslEngine::from_xml("rusak", "ini bukan XML CSL <style>", "id-ID").is_err());
    assert!(CslEngine::load("tidak-ada-gaya-xyz", Some(tmp.as_path()), "id-ID").is_err());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn rtf_ooxml_and_utf8_escaping_safety() {
    let spans = vec![
        RichSpan {
            text: "René {A} & \"B\" \\".to_string(),
            italic: true,
            bold: false,
            underline: false,
            superscript: false,
            subscript: false,
            small_caps: false,
            link: None,
        },
        RichSpan {
            text: " <script>alert(1)</script>\nBaris baru dengan emoji 🧪".to_string(),
            italic: false,
            bold: true,
            underline: false,
            superscript: true,
            subscript: false,
            small_caps: false,
            link: Some("https://doi.org/10.1234/test".to_string()),
        },
    ];
    let para = ParagraphFormatSpec::apa();
    let rtf = spans_to_rtf(&spans, &para);
    assert_eq!(
        rtf.chars().filter(|c| *c == '{').count(),
        rtf.chars().filter(|c| *c == '}').count(),
        "kurawal RTF selalu seimbang: {rtf}"
    );
    assert!(rtf.contains("\\super "), "superscript dipertahankan");
    assert!(rtf.contains("\\line "), "newline menjadi \\line pada RTF");

    let ooxml = runs_to_ooxml(&spans, None, None);
    assert!(ooxml.contains("&amp;"), "ampersand di-escape");
    assert!(
        ooxml.contains("&lt;script&gt;"),
        "<script di-escape sebagai teks"
    );
    assert!(!ooxml.contains("<script>"));
    assert!(ooxml.contains("superscript"));

    let p = spans_to_ooxml_paragraph(&spans, &para);
    assert!(p.starts_with("<w:p>") && p.ends_with("</w:p>"));
}

// ---------------------------------------------------------------------------
// Audit A-P0-07: karakter kendali ilegal XML 1.0 harus dibuang, bukan diteruskan.
// ---------------------------------------------------------------------------

#[test]
fn xml_escape_membuang_karakter_kendali_ilegal_xml10() {
    let masuk = "A\u{0}B\u{1}C\u{8}D\u{B}E\u{C}F\u{1F}G\u{7F}H";
    let hasil = crate::rich::xml_escape(masuk);
    for ilegal in ['\u{0}', '\u{1}', '\u{8}', '\u{B}', '\u{C}', '\u{1F}'] {
        assert!(
            !hasil.contains(ilegal),
            "karakter ilegal {:?} masih ada di {hasil:?}",
            ilegal
        );
    }
    assert!(hasil.contains('A') && hasil.contains('H'));
    // `\u{7F}` (DEL) masih termasuk rentang legal XML 1.0 (#x20-#xD7FF), jadi dipertahankan.
    assert!(
        hasil.contains('\u{7F}'),
        "DEL legal XML 1.0 dan harus dipertahankan"
    );

    // Spasi, tab, dan newline tetap legal.
    let legal = crate::rich::xml_escape("baris1\nbaris2\ttab");
    assert!(legal.contains('\n') && legal.contains('\t'));

    // Escape dasar tetap bekerja.
    assert_eq!(
        crate::rich::xml_escape("a & b < c > d \"e\""),
        "a &amp; b &lt; c &gt; d &quot;e&quot;"
    );
}

#[test]
fn rtf_hyperlink_tidak_dapat_merusak_struktur_kontrol() {
    let spans = vec![RichSpan {
        text: "tautan".to_string(),
        link: Some("https://contoh.test/a\\b{c}d\"e f".to_string()),
        ..RichSpan::default()
    }];
    let rtf = crate::rich::spans_to_rtf(&spans, &ParagraphFormatSpec::apa());
    let fldinst = rtf
        .split("fldinst HYPERLINK \"")
        .nth(1)
        .expect("field HYPERLINK harus ada");
    let target = fldinst.split('"').next().unwrap_or_default();
    assert!(
        !target.contains('\\'),
        "backslash masih ada di target: {target}"
    );
    assert!(!target.contains('{') && !target.contains('}'));
    assert!(
        target.starts_with("https://contoh.test/ab"),
        "target: {target}"
    );
}
