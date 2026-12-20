//! Operasi Word berbasis `WordDocumentPort` — diuji dengan `MockDocument` di semua OS,
//! dan dijalankan terhadap `WordBridge` (COM `WINWORD.EXE`) lewat adapter di bawah saat aplikasi dipakai di Windows.

use std::path::Path;

use sitasirs_core_model::Reference;
use sitasirs_csl_engine::{CitationInput, CslEngine, ParagraphFormatSpec, RichSpan};
use sitasirs_word_bridge_win::WordBridge;
use sitasirs_word_protocol::{
    FieldInsertionSpec, WordDocumentPort, WordFieldInfo, WordPortError,
    insert_citation_and_refresh, refresh_document,
};

use crate::state::PickerMode;

pub fn format_inputs_for(
    refs: &[Reference],
    mode: PickerMode,
    locator: &str,
    prefix: &str,
    suffix: &str,
) -> Vec<CitationInput> {
    refs.iter()
        .map(|r| {
            let mut input = CitationInput::new(r);
            input.options.narrative = matches!(mode, PickerMode::Narrative);
            input.options.suppress_author = matches!(mode, PickerMode::SuppressAuthor);
            if !locator.trim().is_empty() {
                input.options.locator = Some(locator.trim().to_string());
                input.options.locator_label = Some("page".to_string());
            }
            if !prefix.trim().is_empty() {
                input.options.prefix = Some(prefix.trim().to_string());
            }
            if !suffix.trim().is_empty() {
                input.options.suffix = Some(suffix.trim().to_string());
            }
            input
        })
        .collect()
}

/// Menyisipkan klaster sitasi ke dokumen (field `wdFieldAddin` = 81, kode `ADDIN CSL_CITATION`)
/// dan memperbarui daftar pustaka dalam satu UndoRecord (`insert_citation_and_refresh`).
pub fn insert_citations_in_port<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    engine: &CslEngine,
    refs: &[Reference],
    mode: PickerMode,
    locator: &str,
    prefix: &str,
    suffix: &str,
) -> Result<String, String> {
    if refs.is_empty() {
        return Err("Belum ada referensi yang dipilih untuk dikutip.".to_string());
    }
    let inputs = format_inputs_for(refs, mode, locator, prefix, suffix);
    let preview = engine
        .format_citation(&inputs)
        .map_err(|e| format!("Gagal memformat sitasi: {e}"))?
        .plain;
    insert_citation_and_refresh(doc, engine, &inputs).map_err(|e| e.to_string())?;
    Ok(preview)
}

/// Merefresh seluruh field sitasi SitasiRS dan daftar pustaka di dokumen dengan gaya aktif.
pub fn refresh_bib_in_port<P: WordDocumentPort + ?Sized>(
    doc: &mut P,
    engine: &CslEngine,
) -> Result<(usize, usize), String> {
    let sum = refresh_document(doc, engine).map_err(|e| e.to_string())?;
    Ok((sum.citations_updated, sum.bibliography_entries))
}

/// Adapter atas `WordBridge` agar workflow `word-protocol` dapat dipanggil saat jendela `SitasiRS`
/// yang sedang di depan (mis. setelah pengguna memilih referensi di Quick Citation Picker).
/// Operasi COM tetap menuju dokumen & kursor aktif di `WINWORD.EXE`.
pub struct BridgeWordTarget<'a> {
    pub bridge: &'a mut WordBridge,
}

impl WordDocumentPort for BridgeWordTarget<'_> {
    fn document_name(&self) -> String {
        self.bridge.document_name()
    }

    fn is_word_foreground(&self) -> bool {
        true
    }

    fn start_undo_record(&mut self, name: &str) -> Result<(), WordPortError> {
        self.bridge.start_undo_record(name)
    }

    fn end_undo_record(&mut self) -> Result<(), WordPortError> {
        self.bridge.end_undo_record()
    }

    fn insert_text_at_selection(&mut self, text: &str) -> Result<(), WordPortError> {
        self.bridge.insert_text_at_selection(text)
    }

    fn insert_field(&mut self, spec: &FieldInsertionSpec) -> Result<(), WordPortError> {
        self.bridge.insert_field(spec)
    }

    fn list_fields(&self) -> Result<Vec<WordFieldInfo>, WordPortError> {
        self.bridge.list_fields()
    }

    fn update_field(
        &mut self,
        index: usize,
        new_code: &str,
        new_spans: &[RichSpan],
    ) -> Result<(), WordPortError> {
        self.bridge.update_field(index, new_code, new_spans)
    }

    fn unlink_field(&mut self, index: usize) -> Result<(), WordPortError> {
        self.bridge.unlink_field(index)
    }

    fn set_bibliography_paragraphs(
        &mut self,
        code: &str,
        paragraphs: &[Vec<RichSpan>],
        paragraph_format: &ParagraphFormatSpec,
    ) -> Result<(), WordPortError> {
        self.bridge
            .set_bibliography_paragraphs(code, paragraphs, paragraph_format)
    }

    fn bibliography_texts(&self) -> Result<Vec<String>, WordPortError> {
        self.bridge.bibliography_texts()
    }

    fn unlink_all_addin_fields(&mut self) -> Result<usize, WordPortError> {
        self.bridge.unlink_all_addin_fields()
    }

    fn save_snapshot_docx(&self, dest_path: &Path) -> Result<(), WordPortError> {
        self.bridge.save_snapshot_docx(dest_path)
    }

    fn export_clean_docx_to(&self, dest_path: &Path) -> Result<usize, WordPortError> {
        self.bridge.export_clean_docx_to(dest_path)
    }
}
