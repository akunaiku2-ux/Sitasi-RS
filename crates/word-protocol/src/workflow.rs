//! Orkestrasi kerja terhadap `WordDocumentPort` (bekerja pada `MockDocument` lintas OS maupun jembatan COM
//! Word asli): sisip sitasi, refresh seluruh sitasi & daftar pustaka dengan penomoran numerik urutan
//! kemunculan pertama yang konsisten, dan *Export Clean Copy* (`*_clean.docx`).

use std::path::{Path, PathBuf};

use sitasirs_core_model::Reference;
use sitasirs_csl_engine::{CitationInput, CslEngine, RichSpan};
use sitasirs_id_norm::generate_citekey;

use crate::model::{FieldInsertionSpec, UndoRecordGuard, WordDocumentPort, WordPortError};
use crate::traveling::{
    CitationClusterData, CitationItemData, build_csl_bibliography_code, build_csl_citation_code,
    classify_field_code, extract_citation_data,
};

/// Menyisipkan SATU field sitasi `ADDIN CSL_CITATION` berisi data klaster `CitationClusterData`
/// dengan hasil render `display_spans` tanpa memperbarui daftar pustaka.
pub fn insert_citation_field_only<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    code: String,
    display_spans: &[RichSpan],
) -> Result<(), WordPortError> {
    if !doc.is_word_foreground() {
        return Err(WordPortError::NotWordForeground);
    }
    doc.insert_field(&FieldInsertionSpec {
        code: crate::wrap_field_instruction(&code),
        display_spans: display_spans.to_vec(),
        paragraph_format: None,
    })
}

fn dedupe_cited_refs_in_order(clusters: &[CitationClusterData]) -> Vec<Reference> {
    let mut out: Vec<Reference> = Vec::new();
    for cl in clusters {
        for it in &cl.items {
            let mut exists = false;
            for known in &out {
                let same_local = it
                    .local_reference_id
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .zip(Some(known.id.as_str()))
                    .is_some_and(|(a, b)| a == b);
                let doi_a = sitasirs_id_norm::normalize_doi(&it.reference.doi);
                let doi_b = sitasirs_id_norm::normalize_doi(&known.doi);
                let same_doi = doi_a.is_some() && doi_a == doi_b;
                if same_local || same_doi {
                    exists = true;
                    break;
                }
            }
            if !exists {
                out.push(it.reference.clone());
            }
        }
    }
    out
}

fn build_bib_paragraphs_spans(
    engine: &CslEngine,
    refs: &[Reference],
) -> Result<(Vec<Vec<RichSpan>>, sitasirs_csl_engine::ParagraphFormatSpec), WordPortError> {
    if refs.is_empty() {
        return Ok((Vec::new(), sitasirs_csl_engine::ParagraphFormatSpec::apa()));
    }
    let bib = engine
        .format_bibliography(refs)
        .map_err(|e| WordPortError::ComError(e.to_string()))?;
    Ok((
        bib.items.into_iter().map(|i| i.spans).collect(),
        bib.paragraph_format,
    ))
}

/// Menulis ulang daftar pustaka SitasiRS berdasarkan seluruh sitasi SitasiRS yang ada di dokumen (dikumpulkan
/// dari `itemData` tertanam di field sitasi, urut sesuai kemunculan pertamanya di dokumen — persis IEEE/Vancouver!).
pub fn refresh_bibliography_only<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    engine: &CslEngine,
) -> Result<usize, WordPortError> {
    if !doc.is_word_foreground() {
        return Err(WordPortError::NotWordForeground);
    }
    let fields = doc.list_fields()?;
    let mut clusters = Vec::new();
    for f in &fields {
        if is_sitasirs_cit(&f.code) {
            if let Some(c) = extract_citation_data(&f.code) {
                clusters.push(c);
            }
        }
    }
    let cited = dedupe_cited_refs_in_order(&clusters);
    let (paras_spans, para_fmt) = build_bib_paragraphs_spans(engine, &cited)?;
    let bib_code = build_csl_bibliography_code(engine.style_id(), engine.locale_tag());
    if paras_spans.is_empty() {
        // Tidak ada sitasi lagi di dokumen — kosongkan paragraf hasil daftar pustaka bila ada.
        doc.set_bibliography_paragraphs(&bib_code, &[], &para_fmt)?;
    } else {
        doc.set_bibliography_paragraphs(&bib_code, &paras_spans, &para_fmt)?;
    }
    Ok(cited.len())
}

fn is_sitasirs_cit(code: &str) -> bool {
    classify_field_code(code) == crate::FieldOrigin::SitasiCitation
}

/// Menyisipkan sitasi baru di kursor lalu memperbarui daftar pustaka dalam **satu** UndoRecord sehingga
/// satu kali `Ctrl+Z` menghapus sitasi dan daftar pustaka kembali bersih (`§9.1` & `§6.3`).
pub fn insert_citation_and_refresh<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    engine: &CslEngine,
    inputs: &[CitationInput],
) -> Result<(), WordPortError> {
    if !doc.is_word_foreground() {
        return Err(WordPortError::NotWordForeground);
    }
    if inputs.is_empty() {
        return Ok(());
    }
    let ft = engine
        .format_citation(inputs)
        .map_err(|e| WordPortError::ComError(e.to_string()))?;
    let cit_items: Vec<CitationItemData> = inputs
        .iter()
        .map(|it| {
            let mut c = CitationItemData::from_reference(&it.reference);
            c.locator = it.options.locator.clone();
            c.label = it.options.locator_label.clone();
            c.prefix = it.options.prefix.clone();
            c.suffix = it.options.suffix.clone();
            c.suppress_author = it.options.suppress_author;
            c
        })
        .collect();
    let cluster = CitationClusterData::new(cit_items);
    let code = crate::wrap_field_instruction(&build_csl_citation_code(&cluster, &ft.plain));

    // Satu UndoRecord mencakup penyisipan field sitasi + penyusunan ulang daftar pustaka.
    let mut guard = UndoRecordGuard::start(doc, "SitasiRS: Sisip Sitasi")?;
    guard.insert_field(&FieldInsertionSpec {
        code,
        display_spans: ft.spans,
        paragraph_format: None,
    })?;
    refresh_bibliography_only(&mut *guard, engine)?;
    guard.finish()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshSummary {
    pub citations_updated: usize,
    pub bibliography_entries: usize,
    pub skipped_locked: usize,
}

/// Me-refresh seluruh field SitasiRS (`ADDIN CSL_CITATION` milik SitasiRS) dan daftar pustaka menggunakan
/// `engine` (gaya & locale yang diinginkan pengguna) dalam satu sesi driver (penomoran numerik tepat).
/// Field Zotero dan Mendeley TIDAK diubah kecuali pengguna secara eksplisit menjalankan fungsi migrasi terpisah.
pub fn refresh_document<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    engine: &CslEngine,
) -> Result<RefreshSummary, WordPortError> {
    if !doc.is_word_foreground() {
        return Err(WordPortError::NotWordForeground);
    }
    let fields = doc.list_fields()?;

    let mut target_indices: Vec<usize> = Vec::new();
    let mut clusters: Vec<CitationClusterData> = Vec::new();
    let mut skipped_locked = 0_usize;

    for f in &fields {
        if is_sitasirs_cit(&f.code) {
            if let Some(c) = extract_citation_data(&f.code) {
                if f.is_locked {
                    skipped_locked += 1;
                    continue;
                }
                target_indices.push(f.index);
                clusters.push(c);
            }
        }
    }

    let mut groups: Vec<Vec<CitationInput>> = Vec::with_capacity(clusters.len());
    let mut note_nums: Vec<Option<usize>> = Vec::with_capacity(clusters.len());
    for (gi, cl) in clusters.iter().enumerate() {
        let mut grp = Vec::new();
        for item in &cl.items {
            // Pastikan citekey tidak kosong agar konverter Entry tidak menghasilkan key duplikat antar-item.
            let mut r = item.reference.clone();
            if r.citekey.trim().is_empty() {
                r.citekey = generate_citekey("{author}{year}{firstword}", &[], r.year, &r.title);
            }
            grp.push(CitationInput {
                reference: r,
                options: sitasirs_csl_engine::CitationOptions {
                    locator: item.locator.clone(),
                    locator_label: item.label.clone(),
                    prefix: item.prefix.clone(),
                    suffix: item.suffix.clone(),
                    suppress_author: item.suppress_author,
                    narrative: false,
                },
            });
        }
        groups.push(grp);
        let nn = if cl.is_note { Some(gi + 1) } else { None };
        note_nums.push(nn);
    }

    let formatted = engine
        .format_citations_in_order(&groups, &note_nums)
        .map_err(|e| WordPortError::ComError(e.to_string()))?;

    let cited_refs = dedupe_cited_refs_in_order(&clusters);
    let (bib_spans, bib_fmt) = build_bib_paragraphs_spans(engine, &cited_refs)?;
    let bib_code = crate::wrap_field_instruction(&build_csl_bibliography_code(
        engine.style_id(),
        engine.locale_tag(),
    ));

    let mut guard = UndoRecordGuard::start(doc, "SitasiRS: Refresh Sitasi & Daftar Pustaka")?;
    {
        let port = guard.port_mut();
        for (i, idx) in target_indices.iter().enumerate() {
            let Some(cl) = clusters.get(i) else { continue };
            let ft = formatted.get(i).cloned().unwrap_or_default();
            let new_code = crate::wrap_field_instruction(&build_csl_citation_code(cl, &ft.plain));
            let res = port.update_field(*idx, &new_code, &ft.spans);
            if let Err(e) = res {
                // Field locked bisa saja berubah status selama operasi — lewati bila error kunci.
                if e.to_string().contains("terkunci") {
                    skipped_locked += 1;
                    continue;
                }
                return Err(e);
            }
        }
        if bib_spans.is_empty() {
            port.set_bibliography_paragraphs(&bib_code, &[], &bib_fmt)?;
        } else {
            port.set_bibliography_paragraphs(&bib_code, &bib_spans, &bib_fmt)?;
        }
    }
    guard.finish()?;

    Ok(RefreshSummary {
        citations_updated: target_indices.len().min(formatted.len()),
        bibliography_entries: cited_refs.len(),
        skipped_locked,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanCopyResult {
    pub path: PathBuf,
    pub fields_unlinked: usize,
}

/// Menyimpan `*_clean.docx` di `dest_dir` (`MASTER_PROMPT.md` §5.6: *Export Clean Copy* tanpa mengubah
/// dokumen asli di disk maupun jendela Word yang sedang dibuka).
pub fn export_clean_copy_to_dir(
    doc: &dyn WordDocumentPort,
    dest_dir: &Path,
) -> Result<CleanCopyResult, WordPortError> {
    std::fs::create_dir_all(dest_dir).map_err(|e| WordPortError::Io {
        path: dest_dir.display().to_string(),
        message: e.to_string(),
    })?;
    let raw_name = doc.document_name();
    let stem_raw = raw_name
        .trim_end_matches(".docx")
        .trim_end_matches(".docm")
        .trim_end_matches(".doc")
        .trim();
    let clean_stem: String = if stem_raw.is_empty() || stem_raw == "Dokumen1" {
        "Dokumen".to_string()
    } else {
        stem_raw
            .chars()
            .filter(|c| {
                !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
                    && !c.is_control()
            })
            .collect()
    };
    let target = dest_dir.join(format!("{clean_stem}_clean.docx"));
    let count = doc.export_clean_docx_to(&target)?;
    Ok(CleanCopyResult {
        path: target,
        fields_unlinked: count,
    })
}

/// Mengumpulkan `Reference` unik yang saat ini dikutip di dokumen (dipakai auditor: laporan sitasi yang belum ada di daftar pustaka).
pub fn collect_cited_references_in_doc(
    doc: &dyn WordDocumentPort,
) -> Result<Vec<Reference>, WordPortError> {
    let fields = doc.list_fields()?;
    let mut clusters = Vec::new();
    for f in fields {
        if classify_field_code(&f.code).is_citation() {
            if let Some(c) = extract_citation_data(&f.code) {
                clusters.push(c);
            }
        }
    }
    Ok(dedupe_cited_refs_in_order(&clusters))
}
