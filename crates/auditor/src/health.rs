//! Laporan kesehatan sitasi `.docx` 4 bagian (`MASTER_PROMPT.md` §5.7.2 — 100% deterministik / 0% AI):
//! 1. Referensi berstatus retraksi / *Expression of Concern* yang dikutip di dokumen.
//! 2. Referensi di library (atau koleksi/folder pilihan pengguna) yang belum pernah dikutip di dokumen.
//! 3. Metadata wajib yang kurang pada referensi yang dikutip (judul/penulis/tahun/jurnal/volume/halaman/DOI sesuai tipe).
//! 4. Daftar field sitasi lama Zotero (`ZOTERO_ITEM`) dan Mendeley Desktop (`CSL_CITATION` dengan URI `mendeley.com`
//!    atau `Mendeley Bibliography`) yang masih ada di `.docx` tersebut.

use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use sitasirs_core_model::{Reference, RetractionStatus};
use sitasirs_id_norm::normalize_doi;
use sitasirs_word_protocol::{
    FieldOrigin, classify_field_code, extract_citation_data, inspect_docx, inspect_docx_bytes,
};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::retraction::RetractionWatchIndex;
use crate::{AuditError, status_label_id};

#[derive(Debug, Clone, PartialEq)]
pub struct RetractionCitedItem {
    pub reference_id: String,
    pub title: String,
    pub citekey: String,
    pub doi: String,
    pub status: RetractionStatus,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AuditItem {
    pub reference_id: String,
    pub title: String,
    pub citekey: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MissingMetadataItem {
    pub reference_id: String,
    pub title: String,
    pub citekey: String,
    pub missing_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyCitationItem {
    pub tool_name: String,
    pub preview: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CitationAuditReport {
    pub document_name: String,
    pub retracted_cited: Vec<RetractionCitedItem>,
    pub uncited_references: Vec<AuditItem>,
    pub missing_metadata: Vec<MissingMetadataItem>,
    pub legacy_zotero_mendeley_fields: Vec<LegacyCitationItem>,
    pub total_citations_found: usize,
}

impl CitationAuditReport {
    pub fn to_plain_text(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "LAPORAN AUDIT KESEHATAN SITASI — {}\n\n",
            self.document_name
        ));
        s.push_str(&format!(
            "Bagian 1 — Sitasi Berstatus Retraksi / Expression of Concern ({})\n",
            self.retracted_cited.len()
        ));
        if self.retracted_cited.is_empty() {
            s.push_str("  Tidak ditemukan referensi berstatus retraksi yang dikutip.\n");
        }
        for it in &self.retracted_cited {
            s.push_str(&format!(
                "  - {} [{}] DOI: {}\n    Status: {} — {}\n",
                it.title,
                if it.citekey.is_empty() {
                    "tanpa citekey"
                } else {
                    it.citekey.as_str()
                },
                if it.doi.is_empty() {
                    "-"
                } else {
                    it.doi.as_str()
                },
                status_label_id(it.status),
                it.note
            ));
        }

        s.push_str(&format!(
            "\nBagian 2 — Referensi Library yang Belum Dikutip di Dokumen ({})\n",
            self.uncited_references.len()
        ));
        if self.uncited_references.is_empty() {
            s.push_str("  Semua referensi pada lingkup yang diperiksa sudah dikutip.\n");
        }
        for u in &self.uncited_references {
            s.push_str(&format!("  - {} ({})\n", u.title, u.citekey));
        }

        s.push_str(&format!(
            "\nBagian 3 — Metadata Wajib Kurang pada Referensi yang Dikutip ({})\n",
            self.missing_metadata.len()
        ));
        if self.missing_metadata.is_empty() {
            s.push_str("  Metadata lengkap.\n");
        }
        for m in &self.missing_metadata {
            s.push_str(&format!(
                "  - {} ({}): kurang {}\n",
                m.title,
                m.citekey,
                m.missing_fields.join(", ")
            ));
        }

        s.push_str(&format!(
            "\nBagian 4 — Sitasi Lama Zotero / Mendeley di Dokumen ({})\n",
            self.legacy_zotero_mendeley_fields.len()
        ));
        if self.legacy_zotero_mendeley_fields.is_empty() {
            s.push_str("  Tidak ditemukan field sitasi Zotero maupun Mendeley.\n");
        }
        for l in &self.legacy_zotero_mendeley_fields {
            s.push_str(&format!("  - [{}] {}\n", l.tool_name, l.preview));
        }
        s
    }
}

fn is_journal_like(item_type_str: &str) -> bool {
    matches!(
        item_type_str,
        "article-journal" | "article" | "article-magazine" | "article-newspaper" | "review"
    )
}

/// Menghitung field metadata wajib yang belum terisi pada sebuah referensi.
pub fn missing_metadata_fields(r: &Reference) -> Vec<String> {
    let mut missing = Vec::new();
    if r.title.trim().is_empty() {
        missing.push("Judul".to_string());
    }
    if r.authors_only().is_empty() {
        missing.push("Penulis".to_string());
    }
    if r.year.is_none() {
        missing.push("Tahun".to_string());
    }
    let it_str = r.item_type.as_str();
    if is_journal_like(it_str) {
        if r.container_title.trim().is_empty() {
            missing.push("Nama Jurnal".to_string());
        }
        if r.volume.trim().is_empty() {
            missing.push("Volume".to_string());
        }
        if r.pages.trim().is_empty() {
            missing.push("Halaman".to_string());
        }
        if r.doi.trim().is_empty() {
            missing.push("DOI".to_string());
        }
    } else if matches!(it_str, "book" | "thesis" | "report") {
        if r.publisher.trim().is_empty() {
            missing.push("Penerbit / Instansi".to_string());
        }
    } else if matches!(it_str, "chapter" | "paper-conference") {
        if r.container_title.trim().is_empty() {
            missing.push("Judul Buku / Prosiding".to_string());
        }
        if r.pages.trim().is_empty() {
            missing.push("Halaman".to_string());
        }
    }
    missing
}

fn to_audit_item(r: &Reference) -> AuditItem {
    AuditItem {
        reference_id: r.id.clone(),
        title: r.title.clone(),
        citekey: r.citekey.clone(),
    }
}

/// Murni: menyaring referensi dari `all_refs` yang tidak terdapat di himpunan `cited_reference_ids` maupun `cited_dois`.
pub fn find_uncited_references(
    all_refs: &[Reference],
    cited_reference_ids: &HashSet<String>,
    cited_dois: &HashSet<String>,
) -> Vec<Reference> {
    all_refs
        .iter()
        .filter(|r| {
            if cited_reference_ids.contains(&r.id) {
                return false;
            }
            if let Some(nd) = normalize_doi(&r.doi) {
                if cited_dois.contains(&nd) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

struct CitedSummary {
    ids: HashSet<String>,
    dois: HashSet<String>,
    titles_lower: HashSet<String>,
    refs_for_meta: Vec<Reference>,
}

fn gather_cited_summary(fields: &[sitasirs_word_protocol::ParsedDocxField]) -> CitedSummary {
    let mut sum = CitedSummary {
        ids: HashSet::new(),
        dois: HashSet::new(),
        titles_lower: HashSet::new(),
        refs_for_meta: Vec::new(),
    };
    for f in fields {
        if !classify_field_code(&f.code).is_citation() {
            continue;
        }
        if let Some(cl) = extract_citation_data(&f.code) {
            for it in cl.items {
                if !it.reference.id.is_empty() {
                    sum.ids.insert(it.reference.id.clone());
                }
                if let Some(nd) = normalize_doi(&it.reference.doi) {
                    sum.dois.insert(nd);
                }
                let tl = it.reference.title.trim().to_lowercase();
                if !tl.is_empty() {
                    sum.titles_lower.insert(tl);
                }
                sum.refs_for_meta.push(it.reference);
            }
        }
    }
    sum
}

pub fn audit_docx_file(
    path: &Path,
    library_refs: &[Reference],
    retraction_index: Option<&RetractionWatchIndex>,
) -> Result<CitationAuditReport, AuditError> {
    let insp = inspect_docx(path)?;
    Ok(build_report(
        &insp.document_name,
        &insp,
        library_refs,
        retraction_index,
    ))
}

pub fn audit_docx_bytes(
    bytes: &[u8],
    label: &str,
    library_refs: &[Reference],
    retraction_index: Option<&RetractionWatchIndex>,
) -> Result<CitationAuditReport, AuditError> {
    let insp = inspect_docx_bytes(bytes, label)?;
    Ok(build_report(label, &insp, library_refs, retraction_index))
}

fn build_report(
    doc_name: &str,
    insp: &sitasirs_word_protocol::DocxInspection,
    library_refs: &[Reference],
    retraction_index: Option<&RetractionWatchIndex>,
) -> CitationAuditReport {
    let sum = gather_cited_summary(&insp.fields);
    let mut report = CitationAuditReport {
        document_name: doc_name.to_string(),
        total_citations_found: insp
            .fields
            .iter()
            .filter(|f| classify_field_code(&f.code).is_citation())
            .count(),
        ..CitationAuditReport::default()
    };

    let mut seen_ref_ids: HashSet<String> = HashSet::new();

    // Kumpulkan pula referensi yang judulnya muncul di teks dokumen dari `library_refs` sebagai sumber status retraksi & metadata.
    let doc_lower = insp.plain_text().to_lowercase();
    for r in library_refs {
        let doi_match = normalize_doi(&r.doi).is_some_and(|nd| sum.dois.contains(&nd));
        let title_match =
            !r.title.trim().is_empty() && doc_lower.contains(&r.title.trim().to_lowercase());
        if (!r.id.is_empty() && sum.ids.contains(&r.id)) || doi_match || title_match {
            seen_ref_ids.insert(r.id.clone());
            report_missing_and_retraction(&mut report, r, retraction_index);
        }
    }

    // Tambahkan referensi dari `itemData` tertanam (*traveling library*) yang tidak ada di `library_refs`.
    for tr in &sum.refs_for_meta {
        let dup_local = library_refs.iter().any(|lr| {
            (!tr.id.is_empty() && lr.id == tr.id)
                || normalize_doi(&tr.doi)
                    .is_some_and(|nd| normalize_doi(&lr.doi).as_ref() == Some(&nd))
        });
        if !dup_local && !tr.title.trim().is_empty() {
            report_missing_and_retraction(&mut report, tr, retraction_index);
        }
    }

    // Bagian 2: referensi di `library_refs` yang belum dikutip (berdasarkan ID/doi yang dikutip ATAU judul muncul di dokumen).
    let uncited: Vec<AuditItem> = library_refs
        .iter()
        .filter(|r| {
            if !r.id.is_empty() && (sum.ids.contains(&r.id) || seen_ref_ids.contains(&r.id)) {
                return false;
            }
            if let Some(nd) = normalize_doi(&r.doi) {
                if sum.dois.contains(&nd) {
                    return false;
                }
            }
            let tl = r.title.trim().to_lowercase();
            if !tl.is_empty() && (sum.titles_lower.contains(&tl) || doc_lower.contains(&tl)) {
                return false;
            }
            true
        })
        .map(to_audit_item)
        .collect();
    report.uncited_references = uncited;

    // Bagian 4: Sitasi Zotero / Mendeley Desktop.
    for f in &insp.fields {
        match classify_field_code(&f.code) {
            FieldOrigin::ZoteroCitation | FieldOrigin::ZoteroBibliography => {
                let mut preview = if f.result_text.trim().is_empty() {
                    f.code.trim().chars().take(120).collect::<String>()
                } else {
                    f.result_text.trim().chars().take(160).collect::<String>()
                };
                if preview.contains('\n') {
                    preview = preview.replace('\n', " ");
                }
                report
                    .legacy_zotero_mendeley_fields
                    .push(LegacyCitationItem {
                        tool_name: "Zotero".to_string(),
                        preview,
                    });
            }
            FieldOrigin::MendeleyCitation | FieldOrigin::MendeleyBibliography => {
                let mut preview = if f.result_text.trim().is_empty() {
                    f.code.trim().chars().take(120).collect::<String>()
                } else {
                    f.result_text.trim().chars().take(160).collect::<String>()
                };
                preview = preview.replace('\n', " ");
                report
                    .legacy_zotero_mendeley_fields
                    .push(LegacyCitationItem {
                        tool_name: "Mendeley Desktop".to_string(),
                        preview,
                    });
            }
            _ => {}
        }
    }

    report
}

fn report_missing_and_retraction(
    report: &mut CitationAuditReport,
    r: &Reference,
    rw: Option<&RetractionWatchIndex>,
) {
    // Bagian 1: status retraksi (gabungkan status yang sudah ada di Reference maupun hasil cocok Retraction Watch!).
    let mut status = r.retraction_status;
    let mut note = r.retraction_note.clone();
    if let Some(idx) = rw {
        if let Some(rec) = idx.lookup_doi(&r.doi) {
            status = rec.status;
            note = rec.reason.clone();
        }
    }
    if matches!(
        status,
        RetractionStatus::Retracted | RetractionStatus::ExpressionOfConcern
    ) && !report.retracted_cited.iter().any(|it| {
        (!it.reference_id.is_empty() && it.reference_id == r.id)
            || (!r.doi.is_empty() && normalize_doi(&it.doi) == normalize_doi(&r.doi))
    }) {
        report.retracted_cited.push(RetractionCitedItem {
            reference_id: r.id.clone(),
            title: r.title.clone(),
            citekey: r.citekey.clone(),
            doi: r.doi.clone(),
            status,
            note,
        });
    }

    // Bagian 3: metadata kurang.
    let miss = missing_metadata_fields(r);
    if !miss.is_empty()
        && !report.missing_metadata.iter().any(|m| {
            (!m.reference_id.is_empty() && m.reference_id == r.id)
                || (!r.title.trim().is_empty() && m.title == r.title)
        })
    {
        report.missing_metadata.push(MissingMetadataItem {
            reference_id: r.id.clone(),
            title: if r.title.is_empty() {
                "(tanpa judul)".to_string()
            } else {
                r.title.clone()
            },
            citekey: r.citekey.clone(),
            missing_fields: miss,
        });
    }
}

fn esc_local(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn write_docx_paragraphs_text(lines: &[String]) -> String {
    let mut body = String::from("<w:body>");
    for line in lines {
        body.push_str(&format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            esc_local(line)
        ));
    }
    body.push_str("<w:sectPr/></w:body>");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">{body}</w:document>"
    )
}

/// Menulis laporan audit sebagai file `.docx` valid (ZIP OOXML) yang dapat dibuka langsung di Microsoft Word.
pub fn render_audit_report_docx(
    report: &CitationAuditReport,
    dest: &Path,
) -> Result<PathBuf, AuditError> {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "Laporan Audit Kesehatan Sitasi: {}",
        report.document_name
    ));
    lines.push(format!(
        "Jumlah field sitasi yang terdeteksi: {}",
        report.total_citations_found
    ));
    lines.push("1. Referensi Retraksi / Expression of Concern yang Dikutip".to_string());
    if report.retracted_cited.is_empty() {
        lines.push("Tidak ada.".to_string());
    }
    for it in &report.retracted_cited {
        lines.push(format!(
            "{} — {} (DOI: {})",
            it.title,
            status_label_id(it.status),
            if it.doi.is_empty() {
                "-"
            } else {
                it.doi.as_str()
            }
        ));
    }

    lines.push("2. Referensi Belum Dikutip di Dokumen".to_string());
    if report.uncited_references.is_empty() {
        lines.push("Tidak ada.".to_string());
    }
    for u in &report.uncited_references {
        lines.push(format!("{} ({})", u.title, u.citekey));
    }

    lines.push("3. Metadata Wajib Kurang".to_string());
    if report.missing_metadata.is_empty() {
        lines.push("Metadata lengkap.".to_string());
    }
    for m in &report.missing_metadata {
        lines.push(format!(
            "{}: kurang {}",
            m.title,
            m.missing_fields.join(", ")
        ));
    }

    lines.push("4. Sitasi Lama Zotero / Mendeley di Dokumen".to_string());
    if report.legacy_zotero_mendeley_fields.is_empty() {
        lines.push("Tidak ada sitasi Zotero atau Mendeley yang terdeteksi.".to_string());
    }
    for l in &report.legacy_zotero_mendeley_fields {
        lines.push(format!("[{}] {}", l.tool_name, l.preview));
    }

    let doc_xml = write_docx_paragraphs_text(&lines);
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>";
    let rels_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        </Relationships>";

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut cursor);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let entries = [
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", rels_xml),
            ("word/document.xml", doc_xml.as_str()),
        ];
        for (name, text) in entries {
            zw.start_file(name, opts)
                .map_err(|e| AuditError::Docx(e.to_string()))?;
            zw.write_all(text.as_bytes())
                .map_err(|e| AuditError::Docx(e.to_string()))?;
        }
        zw.finish().map_err(|e| AuditError::Docx(e.to_string()))?;
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| AuditError::Io {
            path: parent.display().to_string(),
            message: e.to_string(),
        })?;
    }
    sitasirs_core_model::atomic_write(dest, &cursor.into_inner()).map_err(|e| AuditError::Io {
        path: dest.display().to_string(),
        message: e.to_string(),
    })?;
    Ok(dest.to_path_buf())
}
