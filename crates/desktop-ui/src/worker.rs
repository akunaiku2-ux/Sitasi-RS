//! Pekerja latar belakang (`std::thread::spawn` tunggal + runtime `tokio` untuk HTTP).
//! Komunikasi ke UI memakai `std::sync::mpsc` dan memanggil `egui::Context::request_repaint()`
//! **hanya saat ada pesan hasil baru** (`MASTER_PROMPT.md` §6.4).
//! Thread ini tidak menyentuh state UI maupun handle `LibraryDb` milik thread utama.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use egui::Context;
use sitasirs_core_model::Reference;
use sitasirs_formats::{
    LinkedPdfCandidate, import_from_mendeley_sqlite_copy, import_from_path,
    import_from_zotero_sqlite_copy,
};
use sitasirs_net_lookup::{
    LookupClient, LookupCredentials, LookupEndpoints, best_title_match, download_open_access_pdf,
};
use sitasirs_pdf_pipeline::{
    extract_local_from_path, sanitize_windows_stem, score_pdf_metadata_match,
};
use sitasirs_storage::LibraryDb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqliteSource {
    Zotero,
    Mendeley,
}

#[derive(Debug)]
pub enum WorkerJob {
    LookupAdd {
        query: String,
        creds: LookupCredentials,
        download_oa: bool,
        max_pdf_mb: u32,
        data_root: PathBuf,
        max_http_response_mb: u32,
        http_timeout_seconds: u64,
    },
    AnalyzePdf {
        path: PathBuf,
        creds: LookupCredentials,
        max_http_response_mb: u32,
        http_timeout_seconds: u64,
    },
    VerifyOnline {
        reference: Reference,
        creds: LookupCredentials,
        max_http_response_mb: u32,
        http_timeout_seconds: u64,
    },
    DownloadOa {
        reference: Reference,
        creds: LookupCredentials,
        max_pdf_mb: u32,
        dest_pdf: PathBuf,
        max_http_response_mb: u32,
        http_timeout_seconds: u64,
    },
    /// Impor berkas referensi **beserta penyimpanannya** dijalankan di thread pekerja sehingga
    /// thread UI tidak pernah memblokir selama tulis SQLite massal (audit `A-P2-03`).
    ImportAndSave {
        path: PathBuf,
        data_root: PathBuf,
        target_collection: Option<String>,
    },
    MigrateSqlite {
        path: PathBuf,
        source: SqliteSource,
    },
}

#[derive(Debug)]
pub enum WorkerEvent {
    LookupAddDone {
        query: String,
        result: Result<Vec<Reference>, String>,
        pdf_file: Option<PathBuf>,
        oa_note: String,
    },
    PdfAnalyzed {
        source_path: PathBuf,
        local_ref: Reference,
        online_ref: Option<Reference>,
        page_count: u32,
        is_scanned: bool,
        note: String,
    },
    VerifyCandidates {
        reference_id: String,
        candidates: Vec<Reference>,
        error: Option<String>,
    },
    OaDownloaded {
        reference_id: String,
        dest_pdf: PathBuf,
        result: Result<String, String>,
    },
    /// Hasil impor berkas: `(label format, baru, digabung, dilewati, doi hasil impor)`.
    ImportSaved {
        path: PathBuf,
        result: Result<(String, usize, usize, usize, Vec<String>), String>,
    },
    SqliteMigrated {
        path: PathBuf,
        result: Result<(Vec<Reference>, Vec<LinkedPdfCandidate>, String), String>,
    },
}

pub struct WorkerHandle {
    pub tx: Sender<WorkerJob>,
    pub rx: Receiver<WorkerEvent>,
    pub pending: usize,
}

fn make_client(
    creds: &LookupCredentials,
    data_root: Option<&std::path::Path>,
    max_http_response_mb: u32,
    http_timeout_seconds: u64,
) -> Result<LookupClient, String> {
    let cache = data_root.map(|r| r.join("cache").join("lookup_http"));
    LookupClient::with_endpoints(
        creds.clone(),
        LookupEndpoints::default(),
        cache.as_deref(),
        Some(max_http_response_mb),
        Some(http_timeout_seconds),
    )
    .map_err(|e| e.to_string())
}

impl WorkerHandle {
    pub fn spawn(ctx: Context, default_cache_root: PathBuf) -> Self {
        let (tx_job, rx_job) = channel::<WorkerJob>();
        let (tx_evt, rx_evt) = channel::<WorkerEvent>();

        let log_root = default_cache_root.clone();
        if let Err(err) = thread::Builder::new()
            .name("sitasirs-lookup-worker".to_string())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build();

                while let Ok(job) = rx_job.recv() {
                    let ev = execute_job(job, &rt, &default_cache_root);
                    if tx_evt.send(ev).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
        {
            eprintln!("Peringatan: gagal memulai thread worker SitasiRS: {err}");
            sitasirs_core_model::append_log(
                &log_root,
                "ERROR",
                "worker",
                &format!("gagal memulai thread worker SitasiRS: {err}"),
            );
        }

        Self {
            tx: tx_job,
            rx: rx_evt,
            pending: 0,
        }
    }

    pub fn submit(&mut self, job: WorkerJob) {
        if self.tx.send(job).is_ok() {
            self.pending += 1;
        }
    }
}

fn execute_job(
    job: WorkerJob,
    rt: &std::io::Result<tokio::runtime::Runtime>,
    fallback_root: &std::path::Path,
) -> WorkerEvent {
    match job {
        WorkerJob::LookupAdd {
            query,
            creds,
            download_oa,
            max_pdf_mb,
            data_root,
            max_http_response_mb,
            http_timeout_seconds,
        } => {
            let cache_root = if data_root.as_os_str().is_empty() {
                fallback_root.to_path_buf()
            } else {
                data_root
            };
            let res: Result<(Vec<Reference>, Option<PathBuf>, String), String> = (|| {
                let client = make_client(
                    &creds,
                    Some(&cache_root),
                    max_http_response_mb,
                    http_timeout_seconds,
                )?;
                let runtime = rt
                    .as_ref()
                    .map_err(|e| format!("Gagal inisialisasi runtime tokio: {e}"))?;
                let mut items: Vec<Reference> = Vec::new();
                match runtime.block_on(client.lookup_complete(&query, true)) {
                    Ok(r) => items.push(r),
                    Err(first_err) => {
                        // Fallback pencarian judul bila input panjang (kemungkinan user menempelkan judul artikel).
                        if query.split_whitespace().count() >= 2 {
                            let found = runtime
                                .block_on(client.search_by_title(&query, 5))
                                .map_err(|e| format!("Lookup '{query}' gagal ({first_err}); pencarian judul juga gagal: {e}"))?;
                            if found.is_empty() {
                                return Err(format!(
                                    "Tidak ditemukan metadata untuk '{query}' ({first_err})."
                                ));
                            }
                            items = found;
                        } else {
                            return Err(format!("Gagal mencari '{query}': {first_err}"));
                        }
                    }
                }

                let mut pdf_file: Option<PathBuf> = None;
                let mut oa_note = String::new();
                if download_oa {
                    if let Some(first) = items.first() {
                        let inbox = cache_root.join("cache").join("oa_inbox");
                        let _ = std::fs::create_dir_all(&inbox);
                        let stem_base = if first.citekey.trim().is_empty() {
                            "pdf_oa".to_string()
                        } else {
                            sanitize_windows_stem(&first.citekey)
                        };
                        let id_suffix = first.id.chars().take(6).collect::<String>();
                        let dest = inbox.join(format!("{stem_base}_{id_suffix}.pdf"));
                        match runtime.block_on(download_open_access_pdf(
                            &client,
                            first,
                            &dest,
                            &creds.polite_pool_email,
                            max_pdf_mb,
                            None,
                        )) {
                            Ok((p, src)) => {
                                pdf_file = Some(p);
                                oa_note = format!("PDF Open Access berhasil diunduh ({src}).");
                            }
                            Err(e) => {
                                oa_note = format!("PDF OA tidak diunduh otomatis: {e}");
                            }
                        }
                    }
                }
                Ok((items, pdf_file, oa_note))
            })();
            match res {
                Ok((items, pdf_file, oa_note)) => WorkerEvent::LookupAddDone {
                    query,
                    result: Ok(items),
                    pdf_file,
                    oa_note,
                },
                Err(msg) => WorkerEvent::LookupAddDone {
                    query,
                    result: Err(msg),
                    pdf_file: None,
                    oa_note: String::new(),
                },
            }
        }

        WorkerJob::AnalyzePdf {
            path,
            creds,
            max_http_response_mb,
            http_timeout_seconds,
        } => {
            let ex = extract_local_from_path(&path);
            let (local_ref, online_ref, page_count, is_scanned, note) = match ex {
                Ok(ex) => {
                    let mut lref = ex.local_reference.clone();
                    let note_base = format!(
                        "Ekstraksi lokal PDF: {} halaman, skor awal {}, kandidat DOI: {}.",
                        ex.page_count,
                        ex.local_reference.confidence_score,
                        ex.primary_doi
                            .clone()
                            .unwrap_or_else(|| "(tidak ada)".to_string())
                    );
                    let note_base = if let Some(pe) = &ex.pdfium_error {
                        format!("{note_base} Catatan PDFium: {pe}")
                    } else {
                        note_base
                    };
                    let mut found_online: Option<Reference> = None;
                    if let Ok(runtime) = rt.as_ref() {
                        if let Ok(client) = make_client(
                            &creds,
                            Some(fallback_root),
                            max_http_response_mb,
                            http_timeout_seconds,
                        ) {
                            if let Some(doi) = &ex.primary_doi {
                                if let Ok(r) = runtime.block_on(client.lookup_by_doi(doi)) {
                                    found_online = Some(r);
                                }
                            }
                            if found_online.is_none() && !ex.candidate_title.trim().is_empty() {
                                if let Ok(cands) =
                                    runtime.block_on(client.search_by_title(&ex.candidate_title, 8))
                                {
                                    if let Some(best) =
                                        best_title_match(&ex.candidate_title, &cands, 0.70)
                                    {
                                        found_online = Some(best);
                                    }
                                }
                            }
                        }
                    }
                    let final_note = if let Some(or) = &found_online {
                        let assess = score_pdf_metadata_match(
                            &lref.title,
                            or,
                            ex.primary_doi.as_ref().is_some_and(|d| {
                                or.doi
                                    .to_ascii_lowercase()
                                    .contains(&d.to_ascii_lowercase())
                            }),
                            ex.is_scanned,
                            false,
                        );
                        lref.confidence_score = assess.score;
                        lref.verification_status = assess.status;
                        format!(
                            "{note_base} Kandidat online ditemukan (skor kecocokan {}): {}",
                            assess.score, assess.reason
                        )
                    } else {
                        format!(
                            "{note_base} Tidak ada kandidat online yang cocok otomatis — metadata lokal digunakan."
                        )
                    };
                    (lref, found_online, ex.page_count, ex.is_scanned, final_note)
                }
                Err(e) => {
                    let r = Reference::new("PDF tidak dapat dibaca");
                    (
                        r,
                        None,
                        0,
                        false,
                        format!("Gagal mengekstrak PDF '{}': {e}", path.display()),
                    )
                }
            };
            WorkerEvent::PdfAnalyzed {
                source_path: path,
                local_ref,
                online_ref,
                page_count,
                is_scanned,
                note,
            }
        }

        WorkerJob::VerifyOnline {
            reference,
            creds,
            max_http_response_mb,
            http_timeout_seconds,
        } => {
            let cache_root = fallback_root.to_path_buf();
            let res: Result<Vec<Reference>, String> = (|| {
                let client = make_client(
                    &creds,
                    Some(&cache_root),
                    max_http_response_mb,
                    http_timeout_seconds,
                )?;
                let runtime = rt.as_ref().map_err(|e| e.to_string())?;
                let mut out: Vec<Reference> = Vec::new();
                if !reference.doi.trim().is_empty() {
                    if let Ok(r) = runtime.block_on(client.lookup_by_doi(&reference.doi)) {
                        out.push(r);
                    }
                }
                if out.is_empty() && !reference.title.trim().is_empty() {
                    out = runtime
                        .block_on(client.search_by_title(&reference.title, 6))
                        .map_err(|e| e.to_string())?;
                }
                Ok(out)
            })();
            match res {
                Ok(candidates) => WorkerEvent::VerifyCandidates {
                    reference_id: reference.id.clone(),
                    candidates,
                    error: None,
                },
                Err(e) => WorkerEvent::VerifyCandidates {
                    reference_id: reference.id.clone(),
                    candidates: Vec::new(),
                    error: Some(e),
                },
            }
        }

        WorkerJob::DownloadOa {
            reference,
            creds,
            max_pdf_mb,
            dest_pdf,
            max_http_response_mb,
            http_timeout_seconds,
        } => {
            let cache_root = fallback_root.to_path_buf();
            let result = (|| -> Result<String, String> {
                let client = make_client(
                    &creds,
                    Some(&cache_root),
                    max_http_response_mb,
                    http_timeout_seconds,
                )?;
                let runtime = rt.as_ref().map_err(|e| e.to_string())?;
                if let Some(parent) = dest_pdf.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                runtime
                    .block_on(download_open_access_pdf(
                        &client,
                        &reference,
                        &dest_pdf,
                        &creds.polite_pool_email,
                        max_pdf_mb,
                        None,
                    ))
                    .map(|(_p, src)| format!("PDF OA terverifikasi berhasil diunduh dari {src}."))
                    .map_err(|e| e.to_string())
            })();
            WorkerEvent::OaDownloaded {
                reference_id: reference.id.clone(),
                dest_pdf,
                result,
            }
        }

        WorkerJob::ImportAndSave {
            path,
            data_root,
            target_collection,
        } => {
            let result = (|| -> Result<(String, usize, usize, usize, Vec<String>), String> {
                let (fmt, refs) = import_from_path(&path).map_err(|e| e.to_string())?;
                let mut db = LibraryDb::open(&data_root).map_err(|e| e.to_string())?;
                let s = db
                    .import_references_batch(&refs, target_collection.as_deref())
                    .map_err(|e| e.to_string())?;
                let dois: Vec<String> = refs
                    .iter()
                    .filter_map(|r| sitasirs_id_norm::normalize_doi(&r.doi))
                    .collect();
                Ok((
                    fmt.label().to_string(),
                    s.inserted,
                    s.merged_into_existing,
                    s.skipped_invalid,
                    dois,
                ))
            })();
            WorkerEvent::ImportSaved { path, result }
        }

        WorkerJob::MigrateSqlite { path, source } => {
            let res = match source {
                SqliteSource::Zotero => import_from_zotero_sqlite_copy(&path),
                SqliteSource::Mendeley => import_from_mendeley_sqlite_copy(&path),
            };
            let result = res
                .map(|sum| {
                    let label = format!(
                        "{}: {} referensi, {} kandidat PDF, {} entri koleksi",
                        sum.source_kind.to_uppercase(),
                        sum.references.len(),
                        sum.linked_pdfs.len(),
                        sum.collections.len()
                    );
                    (sum.references, sum.linked_pdfs, label)
                })
                .map_err(|e| e.to_string());
            WorkerEvent::SqliteMigrated { path, result }
        }
    }
}
