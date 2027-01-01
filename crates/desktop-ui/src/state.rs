//! Tipe-tipe state lokal antarmuka (`SitasiRsApp`) dan logika murni penggabung metadata untuk pengujian.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use sitasirs_core_model::{
    Author, ItemType, ReadingStatus, Reference, VerificationStatus, now_iso8601,
};
use sitasirs_formats::ReferenceFormat;

#[derive(Debug, Clone)]
pub(crate) struct DragRefsPayload(pub Vec<String>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavSelection {
    All,
    Collection(String),
    Unfiled,
    Recent,
    Smart(String),
    Tag(String),
    Retractions,
    Trash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightTab {
    Preview,
    Notes,
    Details,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListViewMode {
    #[default]
    Cards,
    Table,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    Citation,
    Bibliography,
    BibTeX,
    Ris,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerMode {
    Normal,
    Narrative,
    SuppressAuthor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Verified,
    NeedsReview,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortCol {
    Title,
    Authors,
    Journal,
    Year,
    Citekey,
}

pub(crate) const SORT_COLS: [SortCol; 5] = [
    SortCol::Title,
    SortCol::Authors,
    SortCol::Journal,
    SortCol::Year,
    SortCol::Citekey,
];

pub(crate) const STATUS_FILTERS: [StatusFilter; 4] = [
    StatusFilter::All,
    StatusFilter::Verified,
    StatusFilter::NeedsReview,
    StatusFilter::Unresolved,
];

pub(crate) fn sort_col_label(c: SortCol) -> &'static str {
    match c {
        SortCol::Title => "Judul",
        SortCol::Authors => "Penulis",
        SortCol::Journal => "Jurnal",
        SortCol::Year => "Tahun",
        SortCol::Citekey => "Citekey",
    }
}

pub(crate) fn status_filter_label(s: StatusFilter) -> &'static str {
    match s {
        StatusFilter::All => "Semua status",
        StatusFilter::Verified => "Terverifikasi",
        StatusFilter::NeedsReview => "Perlu Cek",
        StatusFilter::Unresolved => "Belum Jelas",
    }
}

pub(crate) fn reading_status_label(s: ReadingStatus) -> &'static str {
    match s {
        ReadingStatus::Unread => "Belum dibaca",
        ReadingStatus::Reading => "Sedang dibaca",
        ReadingStatus::Read => "Sudah dibaca",
        ReadingStatus::KeyPaper => "Artikel kunci",
        ReadingStatus::ToCite => "Akan dikutip",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolsTab {
    AuditDocx,
    CleanCopy,
    TravelingLibrary,
    Retractions,
    ImportMigrate,
    ExportLibrary,
}

pub const PICKABLE_ITEM_TYPES: &[ItemType] = &[
    ItemType::ArticleJournal,
    ItemType::Book,
    ItemType::Chapter,
    ItemType::PaperConference,
    ItemType::Preprint,
    ItemType::Thesis,
    ItemType::Report,
    ItemType::Webpage,
    ItemType::Dataset,
    ItemType::ArticleNewspaper,
    ItemType::ArticleMagazine,
    ItemType::Review,
    ItemType::Manuscript,
    ItemType::Document,
    ItemType::Article,
];

#[derive(Debug, Clone)]
pub struct EditForm {
    pub title: String,
    pub authors_text: String,
    pub year_text: String,
    pub container_title: String,
    pub volume: String,
    pub issue: String,
    pub pages: String,
    pub publisher: String,
    pub doi: String,
    pub isbn: String,
    pub url: String,
    pub citekey: String,
    pub tags_text: String,
    pub abstract_text: String,
    pub item_type: ItemType,
    pub language: String,
}

impl EditForm {
    pub fn blank() -> Self {
        Self::from_reference(&Reference::default())
    }

    /// Apakah pengguna sudah mengisi sesuatu yang berarti (audit `U-P3-11`).
    ///
    /// Dipakai sebelum membuang draf formulir manual tanpa konfirmasi.
    pub fn terisi(&self) -> bool {
        [
            &self.title,
            &self.authors_text,
            &self.year_text,
            &self.container_title,
            &self.volume,
            &self.issue,
            &self.pages,
            &self.publisher,
            &self.doi,
            &self.isbn,
            &self.url,
            &self.citekey,
            &self.tags_text,
            &self.abstract_text,
            &self.language,
        ]
        .iter()
        .any(|v| !v.trim().is_empty())
    }

    pub fn from_reference(r: &Reference) -> Self {
        let authors_text = r
            .authors
            .iter()
            .map(|a| {
                if a.is_single_name || a.literal_name.is_some() {
                    a.display_family()
                } else if a.given_name.trim().is_empty() {
                    format!("{}, ", a.family_name)
                } else {
                    format!("{}, {}", a.family_name, a.given_name)
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let year_text = r.year.map(|y| y.to_string()).unwrap_or_default();
        Self {
            title: r.title.clone(),
            authors_text,
            year_text,
            container_title: r.container_title.clone(),
            volume: r.volume.clone(),
            issue: r.issue.clone(),
            pages: r.pages.clone(),
            publisher: r.publisher.clone(),
            doi: r.doi.clone(),
            isbn: r.isbn.clone(),
            url: r.url.clone(),
            citekey: r.citekey.clone(),
            tags_text: r.tags.join(", "),
            abstract_text: r.abstract_text.clone(),
            item_type: r.item_type,
            language: r.language.clone(),
        }
    }

    pub fn tags_vec(&self) -> Vec<String> {
        self.tags_text
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect()
    }

    pub fn apply_to(&self, base: &Reference) -> Reference {
        let mut out = base.clone();
        out.title = self.title.trim().to_string();
        out.authors = self
            .authors_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|line| {
                if let Some((fam, given)) = line.split_once(',') {
                    Author::person(fam.trim(), given.trim())
                } else {
                    Author::literal(line)
                }
            })
            .collect();
        out.year = self.year_text.trim().parse::<i32>().ok();
        out.container_title = self.container_title.trim().to_string();
        out.volume = self.volume.trim().to_string();
        out.issue = self.issue.trim().to_string();
        out.pages = self.pages.trim().to_string();
        out.publisher = self.publisher.trim().to_string();
        out.doi = self.doi.trim().to_string();
        out.isbn = self.isbn.trim().to_string();
        out.url = self.url.trim().to_string();
        out.citekey = self.citekey.trim().to_string();
        out.abstract_text = self.abstract_text.trim().to_string();
        out.item_type = self.item_type;
        out.language = self.language.trim().to_string();
        out.tags = self.tags_vec();
        out.updated_at = now_iso8601();
        out
    }
}

#[derive(Debug, Clone, Default)]
pub struct FieldChoices {
    pub title: bool,
    pub authors: bool,
    pub year: bool,
    pub container: bool,
    pub volume: bool,
    pub issue: bool,
    pub pages: bool,
    pub doi: bool,
    pub publisher: bool,
    pub abstract_text: bool,
}

impl FieldChoices {
    pub fn all_right() -> Self {
        Self {
            title: true,
            authors: true,
            year: true,
            container: true,
            volume: true,
            issue: true,
            pages: true,
            doi: true,
            publisher: true,
            abstract_text: true,
        }
    }
}

pub struct VerifyDialogState {
    pub open: bool,
    pub note: String,
    pub left_local: Reference,
    pub right_cand: Reference,
    pub candidates: Vec<Reference>,
    pub cand_index: usize,
    pub choices: FieldChoices,
    pub source_pdf: Option<PathBuf>,
    pub page_count: u32,
    pub is_scanned: bool,
    pub attach_pdf_after: bool,
    pub pdf_tex: Option<egui::TextureHandle>,
    pub tex_attempted: bool,
    pub is_new_item: bool,
}

impl VerifyDialogState {
    pub fn empty() -> Self {
        Self {
            open: false,
            note: String::new(),
            left_local: Reference::default(),
            right_cand: Reference::default(),
            candidates: Vec::new(),
            cand_index: 0,
            choices: FieldChoices::default(),
            source_pdf: None,
            page_count: 0,
            is_scanned: false,
            attach_pdf_after: false,
            pdf_tex: None,
            tex_attempted: false,
            is_new_item: false,
        }
    }

    pub fn build_merged(&self) -> Reference {
        let mut m = self.left_local.clone();
        let r = &self.right_cand;
        let c = &self.choices;
        if c.title {
            m.title = r.title.clone();
        }
        if c.authors && !r.authors.is_empty() {
            m.authors = r.authors.clone();
        }
        if c.year {
            m.year = r.year;
        }
        if c.container {
            m.container_title = r.container_title.clone();
        }
        if c.volume {
            m.volume = r.volume.clone();
        }
        if c.issue {
            m.issue = r.issue.clone();
        }
        if c.pages {
            m.pages = r.pages.clone();
        }
        if c.doi {
            m.doi = r.doi.clone();
        }
        if c.publisher {
            m.publisher = r.publisher.clone();
        }
        if c.abstract_text {
            m.abstract_text = r.abstract_text.clone();
        }
        m.isbn = if !m.isbn.trim().is_empty() {
            m.isbn
        } else {
            r.isbn.clone()
        };
        m.url = if !m.url.trim().is_empty() {
            m.url
        } else {
            r.url.clone()
        };
        m.citekey = if m.citekey.trim().is_empty() {
            r.citekey.clone()
        } else {
            m.citekey
        };
        if m.verification_status != VerificationStatus::Verified {
            m.verification_status = VerificationStatus::Verified;
            m.confidence_score = m.confidence_score.max(90);
            m.verification_reason = format!(
                "Diverifikasi pengguna lewat dialog Side-by-Side ({})",
                now_iso8601()
            );
        }
        m
    }
}

pub struct PdfReaderState {
    pub open: bool,
    pub title: String,
    pub pdf_path: Option<PathBuf>,
    pub bytes: Option<Arc<Vec<u8>>>,
    pub page_count: u32,
    pub current_page_1: u32,
    pub zoom_pct: u32,
    pub texture: Option<(u32, u32, egui::TextureHandle)>,
    pub error: Option<String>,
    pub search_input: String,
    pub search_hits: Vec<u32>,
    pub search_info: String,
}

impl PdfReaderState {
    pub fn empty() -> Self {
        Self {
            open: false,
            title: String::new(),
            pdf_path: None,
            bytes: None,
            page_count: 1,
            current_page_1: 1,
            zoom_pct: 100,
            texture: None,
            error: None,
            search_input: String::new(),
            search_hits: Vec::new(),
            search_info: String::new(),
        }
    }

    pub fn open_file(&mut self, path: &Path, title_hint: &str) -> Result<(), String> {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("Tidak dapat membaca {}: {e}", path.display()))?;
        if !sitasirs_pdf_pipeline::has_pdf_magic(&bytes) {
            return Err(format!(
                "Berkas '{}' bukan PDF valid (header %PDF- tidak ditemukan).",
                path.display()
            ));
        }
        let pages = sitasirs_pdf_pipeline::extract_local_from_path(path)
            .ok()
            .map(|e| e.page_count)
            .filter(|c| *c > 0)
            .unwrap_or(1);
        self.open_with(path.to_path_buf(), title_hint.to_string(), bytes, pages);
        Ok(())
    }

    pub fn open_with(&mut self, path: PathBuf, title: String, bytes: Vec<u8>, page_count: u32) {
        self.title = title;
        self.pdf_path = Some(path);
        self.bytes = Some(Arc::new(bytes));
        self.page_count = page_count.max(1);
        self.current_page_1 = 1;
        self.texture = None;
        self.error = None;
        self.search_input.clear();
        self.search_hits.clear();
        self.search_info.clear();
        self.open = true;
    }
}

pub struct ToolsModal {
    pub open: bool,
    pub tab: ToolsTab,
    pub audit_path: String,
    pub audit_report: Option<sitasirs_auditor::CitationAuditReport>,
    pub clean_input: String,
    pub clean_output: String,
    pub clean_status: String,
    pub travel_input: String,
    pub travel_status: String,
    pub rw_csv_path: String,
    pub rw_status: String,
    pub import_path: String,
    pub import_status: String,
    pub zotero_sqlite_path: String,
    pub mendeley_sqlite_path: String,
    pub export_path: String,
    pub export_fmt: ReferenceFormat,
    pub export_all: bool,
    pub export_status: String,
}

impl ToolsModal {
    pub fn empty() -> Self {
        Self {
            open: false,
            tab: ToolsTab::AuditDocx,
            audit_path: String::new(),
            audit_report: None,
            clean_input: String::new(),
            clean_output: String::new(),
            clean_status: String::new(),
            travel_input: String::new(),
            travel_status: String::new(),
            rw_csv_path: String::new(),
            rw_status: String::new(),
            import_path: String::new(),
            import_status: String::new(),
            zotero_sqlite_path: String::new(),
            mendeley_sqlite_path: String::new(),
            export_path: String::new(),
            export_fmt: ReferenceFormat::Bibtex,
            export_all: false,
            export_status: String::new(),
        }
    }
}
