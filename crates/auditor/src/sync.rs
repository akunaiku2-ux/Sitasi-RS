//! Auto-sync atomik `references.bib` (BibTeX) dan `references.yml` (Hayagriva YAML untuk Typst/LaTeX/Pandoc/Obsidian)
//! ke `<root_data>/exports/` (`DataLayout::exports_dir()`).

use std::path::PathBuf;

use sitasirs_core_model::{DataLayout, atomic_write_text};
use sitasirs_formats::{ReferenceFormat, export_references};
use sitasirs_storage::{LibraryDb, ListScope};

use crate::AuditError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncPaths {
    pub bib_path: PathBuf,
    pub yml_path: PathBuf,
    pub exported_count: usize,
}

/// Menulis `references.bib` dan/atau `references.yml` secara atomik ke folder `exports/` di bawah `layout.root`.
pub fn sync_bib_and_yml(
    db: &LibraryDb,
    layout: &DataLayout,
    write_bib: bool,
    write_yml: bool,
) -> Result<SyncPaths, AuditError> {
    let exports_dir = layout.exports_dir();
    std::fs::create_dir_all(&exports_dir).map_err(|e| AuditError::Io {
        path: exports_dir.display().to_string(),
        message: e.to_string(),
    })?;

    let refs = db.list_references(ListScope::All)?;
    let bib_path = exports_dir.join("references.bib");
    let yml_path = exports_dir.join("references.yml");

    if write_bib {
        let bib = export_references(&refs, ReferenceFormat::Bibtex)?;
        atomic_write_text(&bib_path, &bib).map_err(|e| AuditError::Io {
            path: bib_path.display().to_string(),
            message: e.to_string(),
        })?;
    }

    if write_yml {
        let yml = export_references(&refs, ReferenceFormat::HayagrivaYaml)?;
        atomic_write_text(&yml_path, &yml).map_err(|e| AuditError::Io {
            path: yml_path.display().to_string(),
            message: e.to_string(),
        })?;
    }

    Ok(SyncPaths {
        bib_path,
        yml_path,
        exported_count: refs.len(),
    })
}
