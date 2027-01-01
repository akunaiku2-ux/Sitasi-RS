//! Auto-sync ekspor `references.bib`/`.yml` ke `exports/`.

use super::*;

impl SitasiRsApp {
    pub(crate) fn trigger_auto_sync(&mut self, force_manual: bool) {
        let do_bib = force_manual || self.cfg.auto_sync_bib;
        let do_yml = force_manual || self.cfg.auto_sync_yml;
        if self.sync_in_flight || (!do_bib && !do_yml) {
            if force_manual && self.sync_in_flight {
                self.status_message = tr(
                    self.cfg.language,
                    "Sinkronisasi auto-sync sedang berjalan di latar belakang — mohon tunggu.",
                )
                .to_string();
            }
            return;
        }

        let data_root = self.data_root.clone();
        let lang = self.cfg.language;
        let (tx, rx) = channel::<Result<String, String>>();
        let ctx = self.egui_ctx.clone();
        match std::thread::Builder::new()
            .name("sitasirs-auto-sync".to_string())
            .spawn(move || {
                let res = (|| -> Result<String, String> {
                    // Buka handle SQLite baru di thread ini (LibraryDb tidak boleh dibawa lintas thread).
                    let db = LibraryDb::open(&data_root).map_err(|e| {
                        format!(
                            "{} {e}",
                            tr(lang, "Gagal membuka basis data untuk auto-sync:")
                        )
                    })?;
                    let layout = DataLayout::new(&data_root);
                    let sp = sitasirs_auditor::sync_bib_and_yml(&db, &layout, do_bib, do_yml)
                        .map_err(|e| format!("{} {e}", tr(lang, "Auto-sync gagal:")))?;
                    let mut targets = Vec::new();
                    if do_bib {
                        targets.push(sp.bib_path.display().to_string());
                    }
                    if do_yml {
                        targets.push(sp.yml_path.display().to_string());
                    }
                    Ok(format!(
                        "{} {} → {}.",
                        tr(lang, "Sinkronisasi selesai (entri ditulis):"),
                        sp.exported_count,
                        targets.join(", ")
                    ))
                })();
                let _ = tx.send(res);
                ctx.request_repaint();
            }) {
            Ok(_) => {
                self.sync_in_flight = true;
                self.sync_rx = Some(rx);
                if force_manual {
                    self.tools.export_status = tr(
                        lang,
                        "Menyinkronkan references.bib & references.yml di latar belakang...",
                    )
                    .to_string();
                    self.status_message = self.tools.export_status.clone();
                }
            }
            Err(e) => {
                let msg = format!("{} {e}", tr(lang, "Gagal memulai thread auto-sync:"));
                self.tools.export_status = msg.clone();
                self.show_toast(msg);
            }
        }
    }

    pub(crate) fn poll_auto_sync(&mut self) {
        if !self.sync_in_flight {
            return;
        }
        let mut finished: Option<Result<String, String>> = None;
        if let Some(rx) = &self.sync_rx {
            match rx.try_recv() {
                Ok(res) => finished = Some(res),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished = Some(Err(
                        "Thread auto-sync terputus tanpa mengirim hasil.".to_string()
                    ));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(res) = finished {
            self.sync_in_flight = false;
            self.sync_rx = None;
            match res {
                Ok(msg) => {
                    self.tools.export_status = msg.clone();
                    self.show_toast(msg);
                }
                Err(msg) => {
                    self.tools.export_status = msg.clone();
                    self.show_toast(msg);
                }
            }
        }
    }
}
