//! Model dokumen lintas OS (`WordDocumentPort`) dan `MockDocument` untuk uji unit & CI non-Windows,
//! serta RAII `UndoRecordGuard` (sekali `Ctrl+Z` di Word mengembalikan seluruh sisipan sitasi + daftar pustaka).

use std::path::Path;

use sitasirs_csl_engine::{ParagraphFormatSpec, RichSpan, plain_text};
use thiserror::Error;

use crate::WD_FIELD_ADDIN;

#[derive(Debug, Error)]
pub enum WordPortError {
    #[error("Tidak dapat terhubung ke Microsoft Word: {0}")]
    NotRunning(String),
    #[error("Microsoft Word sibuk atau sedang dalam dialog modal: {0}")]
    BusyOrRejected(String),
    #[error(
        "Jendela di depan bukan Microsoft Word (`WINWORD.EXE`) — perintah sitasi dibatalkan demi keamanan."
    )]
    NotWordForeground,
    #[error("Operasi COM ke Microsoft Word gagal: {0}")]
    ComError(String),
    #[error("Format dokumen `.docx` tidak valid atau rusak: {0}")]
    InvalidDocx(String),
    #[error("Berkas tidak dapat dibaca/ditulis ({path}): {message}")]
    Io { path: String, message: String },
    #[error(
        "Fitur jembatan COM hanya tersedia pada sistem operasi Windows (gunakan MockDocument / Export .docx)."
    )]
    UnsupportedPlatform,
}

impl From<quick_xml::Error> for WordPortError {
    fn from(e: quick_xml::Error) -> Self {
        WordPortError::InvalidDocx(e.to_string())
    }
}

impl From<zip::result::ZipError> for WordPortError {
    fn from(e: zip::result::ZipError) -> Self {
        WordPortError::InvalidDocx(e.to_string())
    }
}

/// Lokasi story di dalam dokumen Word (`wdMainTextStory` = utama, footnotes, endnotes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StoryLocation {
    #[default]
    MainText,
    Footnotes,
    Endnotes,
}

/// Spesifikasi penambahan field sitasi baru pada posisi kursor.
#[derive(Debug, Clone)]
pub struct FieldInsertionSpec {
    pub code: String,
    pub display_spans: Vec<RichSpan>,
    pub paragraph_format: Option<ParagraphFormatSpec>,
}

/// Informasi ringkas sebuah field di dalam dokumen (model maupun COM Word, indeks 1-based seperti VBA).
#[derive(Debug, Clone, PartialEq)]
pub struct WordFieldInfo {
    pub index: usize,
    pub field_type: i32,
    pub code: String,
    pub result_text: String,
    pub is_locked: bool,
    pub story: StoryLocation,
}

/// Kontrak antarmuka dokumen Word yang diimplementasikan `MockDocument` (lintas OS) dan jembatan COM
/// (`word-bridge-win` di Windows).
pub trait WordDocumentPort {
    fn document_name(&self) -> String;

    fn is_word_foreground(&self) -> bool {
        true
    }

    fn start_undo_record(&mut self, name: &str) -> Result<(), WordPortError>;
    fn end_undo_record(&mut self) -> Result<(), WordPortError>;

    /// Menyisipkan teks polos di kursor (`Selection.TypeText`).
    fn insert_text_at_selection(&mut self, text: &str) -> Result<(), WordPortError>;

    /// Menambahkan field (`wdFieldAddin = 81` atau nomor lain sesuai `spec`) berisi `spec.code` dan
    /// hasil render `spec.display_spans` pada posisi kursor (`Fields.Add(Range, Type, Text, PreserveFormatting)`).
    fn insert_field(&mut self, spec: &FieldInsertionSpec) -> Result<(), WordPortError>;

    fn list_fields(&self) -> Result<Vec<WordFieldInfo>, WordPortError>;

    /// Memperbarui instruksi field (`Field.Code`) dan hasil tampilannya (`Field.Result`) berdasarkan
    /// indeks 1-based dari `list_fields()`. Menghormati `is_locked`.
    fn update_field(
        &mut self,
        index: usize,
        new_code: &str,
        new_spans: &[RichSpan],
    ) -> Result<(), WordPortError>;

    /// `Field.Unlink(index)`: menghapus field-nya dan menyisakan **teks & format** hasil akhirnya.
    fn unlink_field(&mut self, index: usize) -> Result<(), WordPortError>;

    /// Menulis ulang hasil paragraf daftar pustaka ke field `ADDIN CSL_BIBLIOGRAPHY` yang ada, atau membuatnya
    /// di akhir dokumen dengan paragraf berformat (*hanging indent* 36 pt) dan daftar span (`italic`).
    fn set_bibliography_paragraphs(
        &mut self,
        code: &str,
        paragraphs: &[Vec<RichSpan>],
        paragraph_format: &ParagraphFormatSpec,
    ) -> Result<(), WordPortError>;

    fn bibliography_texts(&self) -> Result<Vec<String>, WordPortError>;

    /// Meng-*unlink* seluruh field `ADDIN` di story utama, menyisakan teks dan formatting hasilnya.
    /// Mengembalikan jumlah field yang di-unlink.
    fn unlink_all_addin_fields(&mut self) -> Result<usize, WordPortError>;

    /// Menyimpan dokumen apa adanya (dengan field) sebagai file `.docx` ke `dest_path`.
    fn save_snapshot_docx(&self, dest_path: &Path) -> Result<(), WordPortError>;

    /// Menulis *Clean Copy* `.docx` (semua field ADDIN di-unlink sehingga hanya tersisa teks dan format
    /// italic/hanging indent, TANPA instruksi field) ke `dest_path` tanpa mengubah dokumen kerja.
    fn export_clean_docx_to(&self, dest_path: &Path) -> Result<usize, WordPortError>;
}

/// Guard RAII: otomatis memanggil `end_undo_record()` saat keluar dari blok (`Drop`).
/// Pola ini menjamin **satu kali tekan Ctrl+Z** mengembalikan seluruh perubahan grup sitasi ini.
pub struct UndoRecordGuard<'a, P: WordDocumentPort + ?Sized> {
    port: &'a mut P,
    closed: bool,
}

impl<'a, P: WordDocumentPort + ?Sized> UndoRecordGuard<'a, P> {
    pub fn start(port: &'a mut P, name: &str) -> Result<Self, WordPortError> {
        port.start_undo_record(name)?;
        Ok(Self {
            port,
            closed: false,
        })
    }

    pub fn finish(mut self) -> Result<(), WordPortError> {
        self.closed = true;
        self.port.end_undo_record()
    }

    pub fn port_mut(&mut self) -> &mut P {
        self.port
    }
}

impl<'a, P: WordDocumentPort + ?Sized> std::ops::Deref for UndoRecordGuard<'a, P> {
    type Target = P;

    fn deref(&self) -> &P {
        self.port
    }
}

impl<'a, P: WordDocumentPort + ?Sized> std::ops::DerefMut for UndoRecordGuard<'a, P> {
    fn deref_mut(&mut self) -> &mut P {
        self.port
    }
}

impl<'a, P: WordDocumentPort + ?Sized> Drop for UndoRecordGuard<'a, P> {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.port.end_undo_record();
        }
    }
}

pub type MockRun = RichSpan;

/// Satu paragraf non-field (teks narasi atau hasil field yang sudah di-unlink).
#[derive(Debug, Clone, PartialEq)]
pub struct MockParagraph {
    pub spans: Vec<MockRun>,
    pub format: ParagraphFormatSpec,
}

impl Default for MockParagraph {
    fn default() -> Self {
        Self {
            spans: Vec::new(),
            format: ParagraphFormatSpec::plain(),
        }
    }
}

/// Field ADDIN di dalam `MockDocument` (bisa berisi beberapa paragraf untuk daftar pustaka).
#[derive(Debug, Clone, PartialEq)]
pub struct MockField {
    pub field_type: i32,
    pub code: String,
    pub result_paragraphs: Vec<Vec<MockRun>>,
    pub paragraph_format: ParagraphFormatSpec,
    pub is_locked: bool,
}

impl MockField {
    pub fn plain_result(&self) -> String {
        self.result_paragraphs
            .iter()
            .map(|p| plain_text(p))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Satu item terurut dalam dokumen mock (urutan persis seperti isi badan dokumen Word!).
#[derive(Debug, Clone, PartialEq)]
pub enum MockItem {
    Paragraph(MockParagraph),
    Field(MockField),
}

#[derive(Debug, Clone)]
pub struct MockUndoEntry {
    pub label: String,
    pub items_before: Vec<MockItem>,
}

/// Dokumen Word tiruan (bekerja di Ubuntu & Windows CI tanpa Word COM). Menyimpan urutan item (`MockItem`)
/// secara linear sehingga posisi field, teks narasi, dan hasil unlink daftar pustaka selalu konsisten 1:1.
#[derive(Debug, Clone)]
pub struct MockDocument {
    pub name: String,
    pub is_foreground_winword: bool,
    pub require_foreground_for_insert: bool,
    pub fields_locked: bool,
    pub items: Vec<MockItem>,
    pub undo_stack: Vec<MockUndoEntry>,
    pub start_undo_calls: usize,
    pub end_undo_calls: usize,
    undo_record_open: bool,
    active_label: Option<String>,
    active_snapshot: Option<Vec<MockItem>>,
}

impl MockDocument {
    pub fn new(name: &str, initial_paragraphs: &[&str]) -> Self {
        Self {
            name: name.to_string(),
            is_foreground_winword: true,
            require_foreground_for_insert: true,
            fields_locked: false,
            items: initial_paragraphs
                .iter()
                .map(|t| {
                    MockItem::Paragraph(MockParagraph {
                        spans: vec![RichSpan::plain(*t)],
                        ..MockParagraph::default()
                    })
                })
                .collect(),
            undo_stack: Vec::new(),
            start_undo_calls: 0,
            end_undo_calls: 0,
            undo_record_open: false,
            active_label: None,
            active_snapshot: None,
        }
    }

    pub fn from_docx_bytes(bytes: &[u8], name: &str) -> Result<Self, WordPortError> {
        let insp = crate::ooxml::inspect_docx_bytes(bytes, name)?;
        Ok(Self::from_blocks(&insp.blocks, name))
    }

    pub fn from_blocks(blocks: &[crate::ooxml::BodyBlock], name: &str) -> Self {
        let mut items = Vec::new();
        for b in blocks {
            match b {
                crate::ooxml::BodyBlock::Paragraph(spans) => {
                    items.push(MockItem::Paragraph(MockParagraph {
                        spans: spans.clone(),
                        ..MockParagraph::default()
                    }))
                }
                crate::ooxml::BodyBlock::Field(pf) => {
                    items.push(MockItem::Field(MockField {
                        field_type: pf.field_type,
                        code: pf.code.clone(),
                        result_paragraphs: pf.paragraph_spans.clone(),
                        paragraph_format: pf
                            .paragraph_format
                            .unwrap_or_else(ParagraphFormatSpec::plain),
                        is_locked: pf.is_locked,
                    }));
                }
            }
        }
        Self {
            name: name.to_string(),
            is_foreground_winword: true,
            require_foreground_for_insert: false,
            fields_locked: false,
            items,
            undo_stack: Vec::new(),
            start_undo_calls: 0,
            end_undo_calls: 0,
            undo_record_open: false,
            active_label: None,
            active_snapshot: None,
        }
    }

    fn snapshot_before_mutate(&mut self, label: &str) {
        if !self.undo_record_open {
            self.undo_stack.push(MockUndoEntry {
                label: label.to_string(),
                items_before: self.items.clone(),
            });
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn undo_once(&mut self) -> bool {
        if let Some(entry) = self.undo_stack.pop() {
            self.items = entry.items_before;
            true
        } else {
            false
        }
    }

    pub fn plain_body_text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for it in &self.items {
            match it {
                MockItem::Paragraph(p) => parts.push(plain_text(&p.spans)),
                MockItem::Field(f) => {
                    for rp in &f.result_paragraphs {
                        parts.push(plain_text(rp));
                    }
                }
            }
        }
        parts.join("\n")
    }

    /// Mengembalikan posisi indeks `self.items` ke-n dari field ke-`one_based_index` (1-based).
    fn item_pos_for_field_index(&self, one_based_index: usize) -> Option<usize> {
        if one_based_index == 0 {
            return None;
        }
        let mut seen = 0_usize;
        for (pos, it) in self.items.iter().enumerate() {
            if matches!(it, MockItem::Field(_)) {
                seen += 1;
                if seen == one_based_index {
                    return Some(pos);
                }
            }
        }
        None
    }

    fn ensure_can_mutate(&self) -> Result<(), WordPortError> {
        if self.require_foreground_for_insert && !self.is_foreground_winword {
            return Err(WordPortError::NotWordForeground);
        }
        Ok(())
    }

    fn field_items_to_blocks(&self, strip_fields: bool) -> Vec<crate::ooxml::BodyBlock> {
        let mut out = Vec::new();
        for it in &self.items {
            match it {
                MockItem::Paragraph(p) => {
                    out.push(crate::ooxml::BodyBlock::Paragraph(p.spans.clone()))
                }
                MockItem::Field(f) => {
                    if strip_fields {
                        for rp in &f.result_paragraphs {
                            out.push(crate::ooxml::BodyBlock::Paragraph(rp.clone()));
                        }
                    } else {
                        out.push(crate::ooxml::BodyBlock::Field(
                            crate::ooxml::ParsedDocxField {
                                field_type: f.field_type,
                                code: f.code.clone(),
                                result_text: f.plain_result(),
                                paragraph_spans: f.result_paragraphs.clone(),
                                paragraph_format: Some(f.paragraph_format),
                                is_locked: f.is_locked,
                            },
                        ));
                    }
                }
            }
        }
        out
    }

    /// Menyimpan *snapshot* ke `dest_path` dengan memilih `strip_fields = true` (teks & format dipertahankan).
    pub fn export_clean_copy_to(&self, dest_path: &Path) -> Result<usize, WordPortError> {
        let mut clone = self.clone();
        let removed = clone.unlink_all_addin_fields()?;
        let bytes = clone.build_snapshot_bytes(true);
        std::fs::write(dest_path, bytes).map_err(|e| WordPortError::Io {
            path: dest_path.display().to_string(),
            message: e.to_string(),
        })?;
        Ok(removed)
    }

    pub fn build_snapshot_bytes(&self, strip_fields: bool) -> Vec<u8> {
        if strip_fields {
            let paras: Vec<(Vec<RichSpan>, ParagraphFormatSpec)> = self
                .items
                .iter()
                .flat_map(|it| match it {
                    MockItem::Paragraph(p) => vec![(p.spans.clone(), p.format)],
                    MockItem::Field(f) => f
                        .result_paragraphs
                        .iter()
                        .cloned()
                        .map(|sp| (sp, f.paragraph_format))
                        .collect(),
                })
                .collect();
            crate::ooxml::write_styled_paragraphs_docx(&paras)
        } else {
            let blocks = self.field_items_to_blocks(false);
            let mut fmts = std::collections::HashMap::new();
            let mut pidx = 0_usize;
            for it in &self.items {
                if matches!(it, MockItem::Paragraph(_)) {
                    if let MockItem::Paragraph(mp) = it {
                        fmts.insert(pidx, mp.format);
                    }
                }
                pidx += 1;
            }
            crate::ooxml::write_mixed_blocks_docx(&blocks, &fmts)
        }
    }

    /// Helper memformat teks paragraf daftar pustaka dari jenis gaya.
    pub fn paragraph_format_for_style_is_hanging(&self) -> bool {
        self.bib_paragraphs_iter()
            .iter()
            .all(|f| (f.paragraph_format.left_indent_pt - 36.0).abs() < 0.01)
    }

    fn bib_paragraphs_iter(&self) -> Vec<&MockField> {
        self.items
            .iter()
            .filter_map(|it| match it {
                MockItem::Field(f) if crate::classify_field_code(&f.code).is_bibliography() => {
                    Some(f)
                }
                _ => None,
            })
            .collect()
    }
}

impl WordDocumentPort for MockDocument {
    fn document_name(&self) -> String {
        self.name.clone()
    }

    fn is_word_foreground(&self) -> bool {
        self.is_foreground_winword
    }

    fn start_undo_record(&mut self, name: &str) -> Result<(), WordPortError> {
        if self.undo_record_open {
            return Err(WordPortError::ComError(
                "UndoRecord sudah terbuka (tidak dapat bersarang)".to_string(),
            ));
        }
        self.undo_record_open = true;
        self.start_undo_calls += 1;
        self.active_label = Some(name.to_string());
        self.active_snapshot = Some(self.items.clone());
        Ok(())
    }

    fn end_undo_record(&mut self) -> Result<(), WordPortError> {
        if self.undo_record_open {
            self.undo_record_open = false;
            self.end_undo_calls += 1;
            if let Some(before) = self.active_snapshot.take() {
                self.undo_stack.push(MockUndoEntry {
                    label: self
                        .active_label
                        .take()
                        .unwrap_or_else(|| "SitasiRS".to_string()),
                    items_before: before,
                });
            }
            self.active_label = None;
        }
        Ok(())
    }

    fn insert_text_at_selection(&mut self, text: &str) -> Result<(), WordPortError> {
        self.ensure_can_mutate()?;
        self.snapshot_before_mutate("Sisip Teks");
        self.items.push(MockItem::Paragraph(MockParagraph {
            spans: vec![RichSpan::plain(text)],
            ..MockParagraph::default()
        }));
        Ok(())
    }

    fn insert_field(&mut self, spec: &FieldInsertionSpec) -> Result<(), WordPortError> {
        self.ensure_can_mutate()?;
        self.snapshot_before_mutate("Sisip Field Sitasi");
        let fmt = spec
            .paragraph_format
            .unwrap_or_else(ParagraphFormatSpec::plain);
        self.items.push(MockItem::Field(MockField {
            field_type: WD_FIELD_ADDIN,
            code: spec.code.trim().to_string(),
            result_paragraphs: vec![spec.display_spans.clone()],
            paragraph_format: fmt,
            is_locked: self.fields_locked,
        }));
        Ok(())
    }

    fn list_fields(&self) -> Result<Vec<WordFieldInfo>, WordPortError> {
        Ok(self
            .items
            .iter()
            .filter_map(|it| match it {
                MockItem::Field(f) => Some(f),
                _ => None,
            })
            .enumerate()
            .map(|(idx, f)| WordFieldInfo {
                index: idx + 1,
                field_type: f.field_type,
                code: crate::wrap_field_instruction(&f.code),
                result_text: f.plain_result(),
                is_locked: f.is_locked,
                story: StoryLocation::MainText,
            })
            .collect())
    }

    fn update_field(
        &mut self,
        index: usize,
        new_code: &str,
        new_spans: &[MockRun],
    ) -> Result<(), WordPortError> {
        self.ensure_can_mutate()?;
        let pos = self.item_pos_for_field_index(index).ok_or_else(|| {
            WordPortError::ComError(format!("Indeks field {index} di luar rentang"))
        })?;
        self.snapshot_before_mutate("Perbarui Field Sitasi");
        if let Some(MockItem::Field(f)) = self.items.get_mut(pos) {
            if f.is_locked {
                return Err(WordPortError::ComError(format!("Field #{index} terkunci.")));
            }
            f.code = new_code.trim().to_string();
            f.result_paragraphs = vec![new_spans.to_vec()];
            Ok(())
        } else {
            Err(WordPortError::ComError("Item bukan field".to_string()))
        }
    }

    fn unlink_field(&mut self, index: usize) -> Result<(), WordPortError> {
        let pos = self
            .item_pos_for_field_index(index)
            .ok_or_else(|| WordPortError::ComError(format!("Indeks field {index} tidak valid")))?;
        if let Some(MockItem::Field(f)) = self.items.get(pos).cloned() {
            let replacements: Vec<MockItem> = f
                .result_paragraphs
                .iter()
                .map(|sp| {
                    MockItem::Paragraph(MockParagraph {
                        spans: sp.clone(),
                        format: f.paragraph_format,
                    })
                })
                .collect();
            self.items.splice(pos..=pos, replacements);
            Ok(())
        } else {
            Err(WordPortError::ComError("Item bukan field".to_string()))
        }
    }

    fn set_bibliography_paragraphs(
        &mut self,
        code: &str,
        paragraphs: &[Vec<MockRun>],
        paragraph_format: &ParagraphFormatSpec,
    ) -> Result<(), WordPortError> {
        self.ensure_can_mutate()?;
        self.snapshot_before_mutate("Perbarui Daftar Pustaka");
        let mf = MockField {
            field_type: WD_FIELD_ADDIN,
            code: code.trim().to_string(),
            result_paragraphs: paragraphs.to_vec(),
            paragraph_format: *paragraph_format,
            is_locked: self.fields_locked,
        };
        let existing_pos = self.items.iter().position(|it| {
            matches!(it, MockItem::Field(f) if crate::classify_field_code(&f.code).is_bibliography())
        });
        match existing_pos {
            Some(p) => self.items[p] = MockItem::Field(mf),
            None => self.items.push(MockItem::Field(mf)),
        }
        Ok(())
    }

    fn bibliography_texts(&self) -> Result<Vec<String>, WordPortError> {
        Ok(self
            .bib_paragraphs_iter()
            .into_iter()
            .flat_map(|f| f.result_paragraphs.iter().map(|p| plain_text(p)))
            .collect())
    }

    fn unlink_all_addin_fields(&mut self) -> Result<usize, WordPortError> {
        let mut removed = 0_usize;
        let mut next_items: Vec<MockItem> = Vec::with_capacity(self.items.len());
        for it in self.items.drain(..) {
            match it {
                MockItem::Field(f)
                    if f.field_type == WD_FIELD_ADDIN
                        || f.code.trim_start().starts_with("ADDIN") =>
                {
                    removed += 1;
                    for sp in f.result_paragraphs {
                        next_items.push(MockItem::Paragraph(MockParagraph {
                            spans: sp,
                            format: f.paragraph_format,
                        }));
                    }
                }
                other => next_items.push(other),
            }
        }
        self.items = next_items;
        Ok(removed)
    }

    fn save_snapshot_docx(&self, dest_path: &Path) -> Result<(), WordPortError> {
        std::fs::write(dest_path, self.build_snapshot_bytes(false)).map_err(|e| {
            WordPortError::Io {
                path: dest_path.display().to_string(),
                message: e.to_string(),
            }
        })?;
        Ok(())
    }

    fn export_clean_docx_to(&self, dest_path: &Path) -> Result<usize, WordPortError> {
        self.export_clean_copy_to(dest_path)
    }
}
