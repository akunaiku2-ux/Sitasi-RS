//! Berkas PDF: ganti nama, ambil dari folder unduhan, dan buka di berkas manager.

use super::*;

impl SitasiRsApp {
    /// Mengganti nama file PDF lampiran pada disk sesuai `cfg.pdf_rename_template` dan menyimpan path
    /// relatif baru ke tabel `attachments`. Mengembalikan `Ok(Some(att_baru))` bila benar-benar dipindah,
    /// `Ok(None)` bila nama sudah sesuai / file tidak ditemukan, `Err` bila operasi gagal.
    pub(crate) fn rename_pdf_attachment(
        &mut self,
        att: &Attachment,
        reference: &Reference,
    ) -> Result<Option<Attachment>, String> {
        let disk = attachment_disk_path(&self.layout, att)
            .map_err(|e| format!("Path lampiran tidak sah: {e}"))?;
        let stem = sitasirs_pdf_pipeline::build_pdf_stem_from_template(
            &self.cfg.pdf_rename_template,
            reference,
        );
        let ideal_name = format!("{stem}.pdf");
        // PENTING: bila nama file sudah sama dengan target ideal, jangan panggil
        // `unique_pdf_target_on_disk` karena fungsi itu menghitung file lama itu sendiri sebagai bentrok (`_2`).
        if disk.file_name().map(|n| n.to_string_lossy().into_owned()) == Some(ideal_name.clone()) {
            return Ok(None);
        }
        if !disk.is_file() {
            return Ok(None);
        }
        let fallback_dir = self.layout.pdfs_dir();
        let dir = disk.parent().unwrap_or(&fallback_dir);
        let target = sitasirs_pdf_pipeline::unique_pdf_target_on_disk(dir, &stem);
        if target == disk {
            return Ok(None);
        }
        std::fs::rename(&disk, &target).map_err(|e| {
            format!(
                "Gagal mengganti nama PDF '{}' menjadi '{}': {e}",
                disk.display(),
                target.display()
            )
        })?;

        let new_name = target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(ideal_name);
        let mut updated = att.clone();
        let mut rel = PathBuf::from(&att.relative_path);
        rel.set_file_name(&new_name);
        updated.relative_path = rel.to_string_lossy().replace('\\', "/");
        updated.original_filename = new_name;

        if let Err(e) = self.db.save_attachment(&updated) {
            // Batalkan rename fisik bila update DB gagal supaya file di disk tetap cocok dengan SQLite.
            let _ = std::fs::rename(&target, &disk);
            return Err(format!(
                "Gagal menyimpan path lampiran PDF ke basis data: {e}"
            ));
        }

        if self
            .pdf_reader
            .pdf_path
            .as_ref()
            .is_some_and(|p| p == &disk)
        {
            self.pdf_reader.pdf_path = Some(target);
        }
        Ok(Some(updated))
    }

    pub(crate) fn rename_attachments_for(&mut self, reference: &Reference) -> (usize, Vec<String>) {
        let atts = self.db.attachments_for(&reference.id).unwrap_or_default();
        let mut renamed = 0_usize;
        let mut errors = Vec::new();
        for att in &atts {
            if !(att.kind.eq_ignore_ascii_case("pdf")
                || att.relative_path.to_ascii_lowercase().ends_with(".pdf"))
            {
                continue;
            }
            match self.rename_pdf_attachment(att, reference) {
                Ok(Some(_)) => renamed += 1,
                Ok(None) => {}
                Err(e) => errors.push(e),
            }
        }
        if renamed > 0 {
            self.refresh_library_view();
            if self.selected_id.as_deref() == Some(reference.id.as_str()) {
                self.select_reference(Some(reference.id.clone()));
            }
        }
        (renamed, errors)
    }

    pub(crate) fn reveal_in_file_manager(&mut self, path: &Path) {
        #[cfg(windows)]
        {
            let res = std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn();
            if let Err(e) = res {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal membuka File Explorer:")
                );
            }
        }
        #[cfg(not(windows))]
        {
            let dir = path.parent().unwrap_or(&self.data_root);
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    /// Membuka folder di berkas pengelola file OS (dipakai untuk folder gaya sitasi kustom).
    pub(crate) fn open_folder_in_file_manager(&mut self, dir: &std::path::Path) {
        let _ = std::fs::create_dir_all(dir);
        #[cfg(windows)]
        {
            if std::process::Command::new("explorer")
                .arg(dir)
                .spawn()
                .is_err()
            {
                self.status_message = crate::i18n::tr(
                    self.cfg.language,
                    "Folder tidak dapat dibuka di perangkat ini.",
                )
                .to_string();
            }
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    /// Menangkap berkas `.pdf` terbaru dari folder Downloads pengguna lalu memasukkannya ke antrean impor.
    pub(crate) fn capture_latest_pdf_from_downloads(&mut self) {
        let lang = self.cfg.language;
        let Some(dl_dir) = sitasirs_core_model::default_downloads_dir() else {
            self.show_toast(crate::i18n::tr(lang, "Folder Downloads tidak ditemukan.").to_string());
            return;
        };
        let Some(latest) = sitasirs_core_model::find_latest_pdf_in_dir(&dl_dir) else {
            self.show_toast(
                crate::i18n::tr(lang, "Tidak ada berkas PDF di folder Downloads.").to_string(),
            );
            return;
        };
        let name = latest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("berkas.pdf")
            .to_string();
        self.enqueue_pdf_paths(&[latest]);
        sitasirs_core_model::append_log(
            &self.data_root,
            "INFO",
            "pdf",
            &format!("PDF terbaru ditangkap dari Downloads: {name}"),
        );
        self.show_toast(format!(
            "{} {name}",
            tr(self.cfg.language, "PDF terbaru diantrekan:")
        ));
    }
}
