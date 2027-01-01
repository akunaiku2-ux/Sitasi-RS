//! Dialog & jendela modal (dipecah per fitur — `AUDIT_REPORT.md` `A-P5-03`).
//!
//! Setiap submodul memuat satu dialog beserta pembantunya; semuanya berupa metode
//! `impl SitasiRsApp`, jadi tidak ada tabel re-export yang perlu dijaga.

use std::path::{Path, PathBuf};

use sitasirs_auditor::{
    RetractionWatchIndex, audit_docx_file, execute_merge, preview_duplicate_merges,
    render_audit_report_docx,
};
use sitasirs_core_model::{HotkeyPreset, Theme, UiLanguage};
use sitasirs_csl_engine::CslEngine;
use sitasirs_formats::{ReferenceFormat, export_to_path};
use sitasirs_storage::ListScope;
use sitasirs_word_protocol::{
    WordDocumentPort, export_clean_docx_file, import_traveling_library, inspect_docx,
};

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, save_file, supports_native_dialog};
use crate::i18n::tr;
use crate::icons::{IconKind, paint_icon};
use crate::state::{FieldChoices, PickerMode, ToolsTab};
use crate::theme::palette_for;
use crate::views_right::render_edit_form_fields;
use crate::widgets::{primary_button, secondary_button, segmented_choice};
use crate::word_ops::{BridgeWordTarget, format_inputs_for, insert_citations_in_port};
use crate::worker::{SqliteSource, WorkerJob};

mod manual_add;
mod merger;
mod pdf_reader;
mod quick_picker;
mod settings;
mod smart_folder;
mod tools;
mod verify;

fn default_clean_dest(input: &Path) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dokumen".to_string());
    parent.join(format!("{stem}_clean.docx"))
}

fn set_choice_by_idx(c: &mut FieldChoices, idx: usize, v: bool) {
    match idx {
        0 => c.title = v,
        1 => c.authors = v,
        2 => c.year = v,
        3 => c.container = v,
        4 => c.volume = v,
        5 => c.issue = v,
        6 => c.pages = v,
        7 => c.doi = v,
        8 => c.publisher = v,
        _ => c.abstract_text = v,
    }
}

fn choice_at(c: &FieldChoices, idx: usize) -> bool {
    match idx {
        0 => c.title,
        1 => c.authors,
        2 => c.year,
        3 => c.container,
        4 => c.volume,
        5 => c.issue,
        6 => c.pages,
        7 => c.doi,
        8 => c.publisher,
        _ => c.abstract_text,
    }
}

