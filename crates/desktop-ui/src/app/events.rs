//! Penanganan peristiwa dari thread pekerja (`WorkerEvent` → state UI).

use super::*;

impl SitasiRsApp {
    pub(crate) fn handle_worker_events(&mut self) {
        let mut batch = Vec::new();
        while let Ok(ev) = self.worker.rx.try_recv() {
            batch.push(ev);
        }
        for ev in batch {
            self.worker.pending = self.worker.pending.saturating_sub(1);
            match ev {
                WorkerEvent::LookupAddDone {
                    query,
                    result,
                    pdf_file,
                    oa_note,
                } => {
                    self.quick_add_busy = false;
                    match result {
                        Ok(items) if items.len() == 1 => {
                            let target_cid = self.quick_add_target_col.take();
                            let mut r = items[0].clone();
                            let existing_id = if !r.doi.trim().is_empty() {
                                self.db
                                    .list_by_exact_doi(&r.doi)
                                    .ok()
                                    .and_then(|v| v.into_iter().next().map(|x| x.id))
                            } else {
                                None
                            };
                            let final_id = if let Some(eid) = existing_id {
                                self.status_message =
                                    msgs::doi_sudah_ada(self.cfg.language, &query);
                                eid
                            } else {
                                match self.db.save_reference(&mut r) {
                                    Ok(()) => r.id.clone(),
                                    Err(e) => {
                                        self.status_message = format!(
                                            "{} {e}",
                                            tr(self.cfg.language, "Gagal menyimpan metadata:")
                                        );
                                        continue;
                                    }
                                }
                            };
                            if let Some(cid) = &target_cid {
                                if let Err(e) = self.db.add_to_collections(
                                    std::slice::from_ref(&final_id),
                                    std::slice::from_ref(cid),
                                ) {
                                    self.status_message
                                        .push_str(&msgs::gagal_masuk_koleksi_akhir(
                                            self.cfg.language,
                                            &e.to_string(),
                                        ));
                                }
                            }
                            if let Some(pf) = pdf_file {
                                if let Ok(att) = self.db.attach_pdf_from_disk(
                                    &final_id,
                                    &pf,
                                    self.cfg.pdf_subfolder_by_year,
                                    None,
                                    false,
                                ) {
                                    if self.cfg.auto_rename_pdf {
                                        if let Ok(Some(r_pdf)) = self.db.get_reference(&final_id) {
                                            if let Err(e) = self.rename_pdf_attachment(&att, &r_pdf)
                                            {
                                                self.status_message.push_str(
                                                    &msgs::gagal_renama_pdf(
                                                        self.cfg.language,
                                                        &e.to_string(),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            if !oa_note.is_empty() {
                                self.status_message.push(' ');
                                self.status_message.push_str(&oa_note);
                            }
                            self.reveal_added_item(&final_id, target_cid);
                            // Sukses = satu-satunya jalur yang menutup dialog & membersihkan isian.
                            self.quick_add_input.clear();
                            self.quick_add_error = None;
                            self.quick_add_dialog_open = false;
                        }
                        Ok(items) if !items.is_empty() => {
                            // Kandidat hasil pencarian judul: tampilkan dialog side-by-side agar user memilih.
                            self.verify.left_local = items[0].clone();
                            self.verify.right_cand = items[0].clone();
                            self.verify.candidates = items;
                            self.verify.cand_index = 0;
                            self.verify.source_pdf = pdf_file;
                            self.verify.attach_pdf_after = self.verify.source_pdf.is_some();
                            self.verify.page_count = 0;
                            self.verify.is_scanned = false;
                            self.verify.is_new_item = true;
                            self.verify.pdf_tex = None;
                            self.verify.tex_attempted = true;
                            self.verify.note = format!(
                                "{oa_note} Hasil pencarian untuk '{query}' — pilih kandidat yang tepat pada bagian kandidat online, lalu simpan."
                            );
                            self.verify.choices = crate::state::FieldChoices::all_right();
                            self.verify.open = true;
                            self.quick_add_input.clear();
                            self.quick_add_error = None;
                            self.quick_add_dialog_open = false;
                        }
                        Ok(_) => {
                            self.quick_add_target_col = None;
                            let pesan = format!(
                                "{} '{query}'.",
                                tr(self.cfg.language, "Tidak ada hasil untuk:")
                            );
                            self.quick_add_error = Some(pesan.clone());
                            self.status_message = pesan;
                        }
                        Err(msg) => {
                            self.quick_add_target_col = None;
                            let pesan = format!(
                                "{} '{query}': {msg}",
                                tr(self.cfg.language, "Pencarian gagal:")
                            );
                            self.quick_add_error = Some(pesan.clone());
                            self.status_message = pesan;
                        }
                    }
                }
                WorkerEvent::PdfAnalyzed {
                    source_path,
                    local_ref,
                    online_ref,
                    page_count,
                    is_scanned,
                    note,
                } => {
                    self.pdf_analyze_in_flight = false;
                    // Progres antrean impor PDF (audit U-P1-04); batch baru dimulai lagi saat
                    // antrean kosong sehingga strip progres tidak menggantung.
                    self.pdf_import_done += 1;
                    if self.pdf_import_queue.is_empty() {
                        self.pdf_import_done = 0;
                    }
                    self.verify.left_local = local_ref.clone();
                    self.verify.right_cand =
                        online_ref.clone().unwrap_or_else(|| local_ref.clone());
                    self.verify.candidates = online_ref.into_iter().collect();
                    self.verify.cand_index = 0;
                    self.verify.source_pdf = Some(source_path);
                    self.verify.page_count = page_count;
                    self.verify.is_scanned = is_scanned;
                    self.verify.is_new_item = true;
                    self.verify.attach_pdf_after = true;
                    self.verify.pdf_tex = None;
                    self.verify.tex_attempted = false;
                    self.verify.note = note;
                    self.verify.choices = crate::state::FieldChoices {
                        title: true,
                        authors: self.verify.right_cand.authors.len() >= local_ref.authors.len()
                            && !self.verify.right_cand.authors.is_empty(),
                        year: self.verify.right_cand.year.is_some(),
                        container: !self.verify.right_cand.container_title.trim().is_empty(),
                        volume: !self.verify.right_cand.volume.trim().is_empty(),
                        issue: !self.verify.right_cand.issue.trim().is_empty(),
                        pages: !self.verify.right_cand.pages.trim().is_empty(),
                        doi: !self.verify.right_cand.doi.trim().is_empty(),
                        publisher: !self.verify.right_cand.publisher.trim().is_empty(),
                        abstract_text: !self.verify.right_cand.abstract_text.trim().is_empty(),
                    };
                    self.verify.open = true;
                }
                WorkerEvent::VerifyCandidates {
                    reference_id,
                    candidates,
                    error,
                } => {
                    if reference_id != self.verify.left_local.id {
                        continue;
                    }
                    if !candidates.is_empty() {
                        self.verify.cand_index = 0;
                        self.verify.right_cand = candidates[0].clone();
                        self.verify.candidates = candidates;
                        let c = &self.verify.right_cand;
                        self.verify.choices = crate::state::FieldChoices {
                            title: !c.title.trim().is_empty(),
                            authors: !c.authors.is_empty(),
                            year: c.year.is_some(),
                            container: !c.container_title.trim().is_empty(),
                            volume: !c.volume.trim().is_empty(),
                            issue: !c.issue.trim().is_empty(),
                            pages: !c.pages.trim().is_empty(),
                            doi: !c.doi.trim().is_empty(),
                            publisher: !c.publisher.trim().is_empty(),
                            abstract_text: !c.abstract_text.trim().is_empty(),
                        };
                        self.verify.note = format!(
                            "Ditemukan {} kandidat online. Gunakan pemilih kandidat untuk memilih yang paling sesuai.",
                            self.verify.candidates.len()
                        );
                        self.verify.open = true;
                    } else if let Some(err) = error {
                        self.verify.note = format!(
                            "{} {err}",
                            tr(self.cfg.language, "Gagal mengambil metadata online:")
                        );
                        self.verify.open = true;
                    } else {
                        self.verify.note =
                            "Tidak ada kandidat online ditemukan untuk DOI/judul tersebut."
                                .to_string();
                        self.verify.open = true;
                    }
                }
                WorkerEvent::OaDownloaded {
                    reference_id,
                    dest_pdf,
                    result,
                } => match result {
                    Ok(msg) => match self.db.attach_pdf_from_disk(
                        &reference_id,
                        &dest_pdf,
                        self.cfg.pdf_subfolder_by_year,
                        None,
                        false,
                    ) {
                        Ok(att) => {
                            let mut extra = String::new();
                            if self.cfg.auto_rename_pdf {
                                if let Ok(Some(r_pdf)) = self.db.get_reference(&reference_id) {
                                    if let Ok(Some(a2)) = self.rename_pdf_attachment(&att, &r_pdf) {
                                        extra = format!(" Nama PDF: {}", a2.original_filename);
                                    }
                                }
                            }
                            self.show_toast(format!("{msg}{extra}"));
                            self.refresh_library_view();
                        }
                        Err(e) => {
                            self.status_message =
                                msgs::pdf_gagal_ditautkan(self.cfg.language, &e.to_string());
                        }
                    },
                    Err(e) => {
                        self.status_message = format!(
                            "{} {e}",
                            tr(self.cfg.language, "Unduh PDF Open Access gagal:")
                        );
                    }
                },
                WorkerEvent::ImportSaved { path, result } => match result {
                    Ok((fmt_label, inserted, merged, skipped, dois)) => {
                        self.tools.import_status = format!(
                            "Impor '{}' ({fmt_label}) berhasil: {inserted} referensi baru, {merged} digabung dengan entri DOI yang sudah ada, {skipped} dilewati.",
                            path.display()
                        );
                        self.status_message = self.tools.import_status.clone();
                        self.search_query.clear();
                        self.status_filter = StatusFilter::All;
                        // Impor berjalan di thread pekerja dengan koneksi SQLite sendiri, jadi
                        // navigasi dan sorotan dihitung ulang setelah data benar-benar tersimpan
                        // (audit A-P2-03).
                        self.refresh_sidebar();
                        self.nav = match self.target_collection_for_insert() {
                            Some(c) => {
                                self.expand_collection_ancestors(&c);
                                self.expanded_collection_ids.insert(c.clone());
                                NavSelection::Collection(c)
                            }
                            None => NavSelection::All,
                        };
                        self.checked_ids.clear();
                        self.refresh_library_view();
                        let doi_set: BTreeSet<String> = dois.into_iter().collect();
                        let imported_idx: Vec<usize> = self
                            .visible_refs
                            .iter()
                            .enumerate()
                            .filter_map(|(i, r)| {
                                let d = sitasirs_id_norm::normalize_doi(&r.doi)?;
                                if doi_set.contains(&d) { Some(i) } else { None }
                            })
                            .collect();
                        if !imported_idx.is_empty() {
                            for i in &imported_idx {
                                if let Some(ir) = self.visible_refs.get(*i) {
                                    self.checked_ids.insert(ir.id.clone());
                                }
                            }
                            if let Some(first_i) = imported_idx.first().copied() {
                                self.sel_anchor = Some(first_i);
                                self.pending_scroll_row = Some(first_i);
                                let first_id = self.visible_refs.get(first_i).map(|r| r.id.clone());
                                self.select_reference(first_id);
                            }
                        }
                    }
                    Err(e) => {
                        self.tools.import_status = format!(
                            "{} '{}': {e}",
                            tr(self.cfg.language, "Gagal membaca file:"),
                            path.display()
                        );
                        self.status_message = self.tools.import_status.clone();
                    }
                },
                WorkerEvent::SqliteMigrated { path, result } => match result {
                    Ok((refs, pdfs, label)) => {
                        let doi_by_old: std::collections::HashMap<String, String> =
                            refs.iter().map(|r| (r.id.clone(), r.doi.clone())).collect();
                        let s = self.db.import_references_batch(&refs, None);
                        let mut attached_count = 0_usize;
                        for cand in &pdfs {
                            if !cand.source_path.is_file() {
                                continue;
                            }
                            let found_id = doi_by_old
                                .get(&cand.reference_id)
                                .filter(|d| !d.trim().is_empty())
                                .and_then(|d| {
                                    self.db
                                        .list_by_exact_doi(d)
                                        .ok()
                                        .and_then(|v| v.into_iter().next().map(|r| r.id))
                                })
                                .or_else(|| {
                                    self.db
                                        .get_reference(&cand.reference_id)
                                        .ok()
                                        .flatten()
                                        .map(|r| r.id)
                                });
                            if let Some(fid) = found_id {
                                if self
                                    .db
                                    .attach_pdf_from_disk(
                                        &fid,
                                        &cand.source_path,
                                        self.cfg.pdf_subfolder_by_year,
                                        None,
                                        false,
                                    )
                                    .is_ok()
                                {
                                    attached_count += 1;
                                }
                            }
                        }
                        match s {
                            Ok(sum) => {
                                self.tools.import_status = format!(
                                    "{label} dari '{}'. Hasil simpan: {} baru, {} sudah ada, {} PDF lokal berhasil disalin ke folder pdfs/ (file sumber tidak diubah).",
                                    path.display(),
                                    sum.inserted,
                                    sum.merged_into_existing,
                                    attached_count
                                );
                                self.status_message = self.tools.import_status.clone();
                                self.nav = NavSelection::All;
                                self.checked_ids.clear();
                                self.refresh_library_view();
                            }
                            Err(e) => {
                                self.tools.import_status = format!(
                                    "{} {e}",
                                    tr(self.cfg.language, "Gagal menyimpan ke DB:")
                                );
                            }
                        }
                    }
                    Err(e) => {
                        self.tools.import_status = format!(
                            "{} {e}",
                            tr(self.cfg.language, "Gagal membaca salinan SQLite:")
                        );
                    }
                },
            }
        }
    }
}
