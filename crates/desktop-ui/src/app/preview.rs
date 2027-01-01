//! Cache pratinjau sitasi (label gaya + render ulang saat pengaturan berubah).

use super::*;

impl SitasiRsApp {
    pub(crate) fn preview_kind_label(&self) -> &'static str {
        match self.preview_kind {
            PreviewKind::Citation => "Sitasi (in-text)",
            PreviewKind::Bibliography => "Daftar Pustaka",
            PreviewKind::BibTeX => "BibTeX",
            PreviewKind::Ris => "RIS",
        }
    }

    pub(crate) fn rebuild_preview_cache(&mut self, reference: &Reference) {
        let engine_style = self.cfg.csl_style_id.clone();
        let locale = self.cfg.csl_locale.clone();
        let key = format!(
            "{}|{}|{}|{}|{}|doi_url={}|lang={:?}",
            reference.id,
            reference.updated_at,
            engine_style,
            locale,
            self.preview_kind_label(),
            self.cfg.doi_as_url,
            self.cfg.language
        );
        if self.preview_cache_key == key {
            return;
        }
        self.preview_cache_key = key;
        self.preview_layout_note.clear();
        let custom_dir = self.layout.csl_styles_dir();
        let text = match self.preview_kind {
            PreviewKind::BibTeX => preview_bibtex_for(reference),
            PreviewKind::Ris => preview_ris_for(reference),
            PreviewKind::Citation => {
                match sitasirs_csl_engine::CslEngine::load(
                    &engine_style,
                    Some(custom_dir.as_path()),
                    &locale,
                ) {
                    Ok(engine) => match engine.format_single_in_text(reference) {
                        Ok(t) => t.plain,
                        Err(e) => {
                            format!("{} {e}", tr(self.cfg.language, "Gagal memformat sitasi:"))
                        }
                    },
                    Err(e) => format!(
                        "{} '{engine_style}': {e}",
                        tr(self.cfg.language, "Gagal memuat gaya CSL:")
                    ),
                }
            }
            PreviewKind::Bibliography => {
                match sitasirs_csl_engine::CslEngine::load(
                    &engine_style,
                    Some(custom_dir.as_path()),
                    &locale,
                ) {
                    Ok(engine) => match engine.format_bibliography(std::slice::from_ref(reference))
                    {
                        Ok(b) => {
                            self.preview_layout_note = format!(
                                "{} {engine_style}. {}",
                                tr(self.cfg.language, "Gaya sitasi aktif:"),
                                tr(
                                    self.cfg.language,
                                    "Salin sitasi ke dokumen untuk mendapatkan format paragraf lengkap."
                                )
                            );
                            b.plain_text()
                        }
                        Err(e) => format!(
                            "{} {e}",
                            tr(self.cfg.language, "Gagal memformat daftar pustaka:")
                        ),
                    },
                    Err(e) => format!(
                        "{} '{engine_style}': {e}",
                        tr(self.cfg.language, "Gagal memuat gaya CSL:")
                    ),
                }
            }
        };
        self.preview_text = if matches!(
            self.preview_kind,
            PreviewKind::Citation | PreviewKind::Bibliography
        ) {
            crate::logic::format_doi_display(&text, self.cfg.doi_as_url)
        } else {
            text
        };
    }
}
