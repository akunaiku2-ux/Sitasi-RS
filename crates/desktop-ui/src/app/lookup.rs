//! Aksi massal pada daftar: terima semua referensi hijau & lookup massal.

use super::*;

impl SitasiRsApp {
    /// Menerima massal referensi `NeedsReview` yang sudah memiliki DOI dan judul lengkap
    /// menjadi `Verified` (tidak menyentuh entri tanpa DOI agar status tetap jujur).
    pub(crate) fn accept_all_green_references(&mut self) {
        let candidates: Vec<_> = self
            .scope_refs
            .iter()
            .filter(|r| {
                r.verification_status == sitasirs_core_model::VerificationStatus::NeedsReview
                    && !r.doi.trim().is_empty()
                    && !r.title.trim().is_empty()
            })
            .cloned()
            .collect();
        // Satu transaksi + satu entri undo untuk seluruh penerimaan (audit A-P2-15).
        let ids: Vec<String> = candidates.iter().map(|r| r.id.clone()).collect();
        let accepted = match self
            .db
            .set_verification_status_bulk(&ids, sitasirs_core_model::VerificationStatus::Verified)
        {
            Ok(n) => n,
            Err(e) => {
                let pesan = format!("Gagal menerima verifikasi massal: {e}");
                sitasirs_core_model::append_log(&self.data_root, "ERROR", "verify", &pesan);
                self.show_toast(pesan);
                return;
            }
        };
        let msg = if accepted > 0 {
            format!("{accepted} referensi ber-DOI diterima sebagai Terverifikasi.")
        } else {
            "Tidak ada referensi Perlu Tinjau yang memiliki DOI lengkap.".to_string()
        };
        sitasirs_core_model::append_log(&self.data_root, "INFO", "verify", &msg);
        self.show_toast(msg);
        self.refresh_library_view();
    }

    /// Mengantrekan pemeriksaan metadata online (maks. 10 item) untuk item terpilih atau `NeedsReview`.
    pub(crate) fn batch_lookup_selected_or_needs_review(&mut self) {
        let selected_ids: BTreeSet<String> = self.action_ids().into_iter().collect();
        let targets: Vec<_> = if !selected_ids.is_empty() {
            self.scope_refs
                .iter()
                .filter(|r| selected_ids.contains(&r.id))
                .cloned()
                .collect()
        } else {
            self.scope_refs
                .iter()
                .filter(|r| {
                    r.verification_status != sitasirs_core_model::VerificationStatus::Verified
                        && (!r.doi.trim().is_empty() || !r.title.trim().is_empty())
                })
                .cloned()
                .collect()
        };
        // Seluruh target diproses; sebelumnya hanya 10 pertama yang diantrekan tanpa penjelasan
        // (audit U-P2-08). Batas aman tetap ada agar antrean tidak meledak: `MAX_BULK_LOOKUP`.
        const MAX_BULK_LOOKUP: usize = 200;
        let total_targets = targets.len();
        let batch: Vec<_> = targets.into_iter().take(MAX_BULK_LOOKUP).collect();
        if batch.is_empty() {
            self.show_toast(
                "Tidak ada referensi yang memenuhi syarat untuk lookup massal.".to_string(),
            );
            return;
        }
        let dilewati = total_targets.saturating_sub(batch.len());
        let creds = self.lookup_creds();
        let count = batch.len();
        for item in batch {
            self.worker.submit(WorkerJob::VerifyOnline {
                reference: item,
                creds: creds.clone(),
                max_http_response_mb: self.cfg.max_http_response_mb,
                http_timeout_seconds: self.cfg.http_timeout_seconds,
            });
        }
        sitasirs_core_model::append_log(
            &self.data_root,
            "INFO",
            "lookup",
            &format!("Lookup massal dimulai untuk {count} referensi."),
        );
        if dilewati > 0 {
            self.show_toast(format!(
                "{} {count} ({} {dilewati})",
                tr(self.cfg.language, "Lookup metadata dimulai untuk:"),
                tr(self.cfg.language, "melebihi batas, dilewati:"),
            ));
        } else {
            self.show_toast(format!(
                "{} {count}",
                tr(self.cfg.language, "Lookup metadata dimulai untuk:"),
            ));
        }
    }
}
