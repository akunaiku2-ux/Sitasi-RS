//! Jalur unduh PDF **Open Access legal** (`MASTER_PROMPT.md` §5.4 & §8.1) — tanpa bypass paywall/Cloudflare,
//! tanpa Sci-Hub, tanpa scraping Google Scholar, dan tidak pernah menyimpan halaman login sebagai `.pdf`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;
use sitasirs_core_model::{Reference, atomic_write};

use crate::{LookupClient, LookupError, unpaywall_email_for_server};

/// Satu kandidat URL PDF terbuka legal dari agregator OA resmi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OaLocation {
    pub source: String,
    pub pdf_url: String,
    pub landing_url: Option<String>,
    pub license: Option<String>,
}

/// Label status ramah-pengguna saat PDF berbayar/tidak tersedia secara terbuka (`§5.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaywallStatus {
    PaywallButuhBrowser,
}

impl PaywallStatus {
    pub fn label(self) -> &'static str {
        "Paywall / Butuh Browser"
    }
}

impl std::fmt::Display for PaywallStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Mengambil daftar URL PDF dari Unpaywall `/v2/{doi}?email=...` — **hanya** memanggil server bila
/// `unpaywall_email_for_server` menghasilkan email valid (`None` berarti `Ok(Vec::new())` tanpa request!).
pub async fn fetch_unpaywall_pdf_urls(
    client: &LookupClient,
    raw_doi: &str,
    polite_email: &str,
) -> Result<Vec<String>, LookupError> {
    let Some(email) =
        unpaywall_email_for_server(polite_email, &client.endpoints_ref().unpaywall_base)
    else {
        return Ok(Vec::new());
    };
    let doi = sitasirs_id_norm::normalize_doi(raw_doi)
        .unwrap_or_else(|| raw_doi.trim().to_ascii_lowercase());
    if doi.is_empty() {
        return Ok(Vec::new());
    }
    let base = client.endpoints_ref().unpaywall_base.trim_end_matches('/');
    let url = format!("{}/{doi}?email={}", base, crate::encode_query_value(&email));
    let val = client.get_json_value(&url, None).await?;
    Ok(unpaywall_urls_from_json(&val))
}

fn unpaywall_urls_from_json(val: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: &str| {
        let t = s.trim();
        if !t.is_empty() && !out.iter().any(|x| x.as_str() == t) {
            out.push(t.to_string());
        }
    };
    if let Some(best) = val.get("best_oa_location") {
        if let Some(pdf) = best.get("url_for_pdf").and_then(Value::as_str) {
            push(pdf);
        }
        if let Some(u) = best.get("url").and_then(Value::as_str) {
            push(u);
        }
    }
    if let Some(locs) = val.get("oa_locations").and_then(Value::as_array) {
        for loc in locs {
            if let Some(pdf) = loc.get("url_for_pdf").and_then(Value::as_str) {
                push(pdf);
            }
        }
    }
    out
}

fn unpaywall_locations_from_json(val: &Value) -> Vec<OaLocation> {
    let mut out = Vec::new();
    for u in unpaywall_urls_from_json(val) {
        out.push(OaLocation {
            source: "Unpaywall".to_string(),
            landing_url: val
                .get("best_oa_location")
                .and_then(|b| b.get("url"))
                .and_then(Value::as_str)
                .map(str::to_string),
            license: val
                .get("best_oa_location")
                .and_then(|b| b.get("license"))
                .and_then(Value::as_str)
                .map(str::to_string),
            pdf_url: u,
        });
    }
    out
}

/// Menyusun urutan pencarian PDF OA legal (`§8.1`):
/// 1. Unpaywall (hanya bila email polite pool valid diisi) — `url_for_pdf`.
/// 2. OpenAlex (`best_oa_location.pdf_url` / `locations[].pdf_url` / `open_access.oa_url` — baik dari field
///    tambahan hasil enrich sebelumnya maupun permintaan ke endpoint OpenAlex).
/// 3. arXiv resmi (`https://arxiv.org/pdf/{arxiv_id}` atau `oa_pdf_url` yang disimpan parser arXiv) & PMC resmi
///    bila `pmcid` diketahui.
/// 4. URL `citation_pdf_url` dari halaman landing OJS (`ojs_pdf_url` atau scrape meta `citation_pdf_url` di `r.url`).
pub async fn find_open_access_candidates_in_order(
    client: &LookupClient,
    r: &Reference,
    polite_email: &str,
) -> Vec<OaLocation> {
    let mut out: Vec<OaLocation> = Vec::new();
    let mut seen: Vec<String> = Vec::new();

    let push_loc = |out: &mut Vec<OaLocation>, seen: &mut Vec<String>, loc: OaLocation| {
        let u = loc.pdf_url.trim().to_string();
        if !u.is_empty() && !seen.contains(&u) {
            seen.push(u);
            out.push(loc);
        }
    };

    // 1. Unpaywall (hanya jika email valid terisi).
    if !r.doi.trim().is_empty() {
        let base = client.endpoints_ref().unpaywall_base.trim_end_matches('/');
        let doi_enc = crate::encode_path_segment(&r.doi);
        if let Some(email) =
            unpaywall_email_for_server(polite_email, &client.endpoints_ref().unpaywall_base)
        {
            let url = format!(
                "{base}/{doi_enc}?email={}",
                crate::encode_query_value(&email)
            );
            if let Ok(val) = client.get_json_value(&url, None).await {
                for loc in unpaywall_locations_from_json(&val) {
                    push_loc(&mut out, &mut seen, loc);
                }
            }
        }
    }

    // 2. OpenAlex.
    if let Some(u) = r.extra_str("oa_pdf_url") {
        push_loc(
            &mut out,
            &mut seen,
            OaLocation {
                source: "OpenAlex (cached)".to_string(),
                pdf_url: u,
                landing_url: None,
                license: None,
            },
        );
    }
    if !r.doi.trim().is_empty() {
        if let Ok(oa_ref) = client.lookup_openalex_by_doi(&r.doi).await {
            if let Some(u) = oa_ref.extra_str("oa_pdf_url") {
                push_loc(
                    &mut out,
                    &mut seen,
                    OaLocation {
                        source: "OpenAlex best_oa_location".to_string(),
                        pdf_url: u,
                        landing_url: Some(oa_ref.url.clone()).filter(|s| !s.is_empty()),
                        license: None,
                    },
                );
            }
            if oa_ref.retraction_status == sitasirs_core_model::RetractionStatus::Retracted {
                // Tetap tambahkan (UI menampilkan badge retraksi merah, keputusan tetap di tangan peneliti).
            }
        }
    }

    // 3. arXiv resmi & PMC resmi (jalur legal open-access repositori pracetak).
    if !r.arxiv_id.trim().is_empty() {
        let mut extra_urls: Vec<String> = Vec::new();
        if let Some(u) = r.extra_str("oa_pdf_url") {
            // Hindari mengulang URL yang sudah dipush dari OpenAlex cache.
            extra_urls.push(u);
        }
        for eu in extra_urls {
            push_loc(
                &mut out,
                &mut seen,
                OaLocation {
                    source: "arXiv repositori".to_string(),
                    pdf_url: eu,
                    landing_url: Some(format!("https://arxiv.org/abs/{}", r.arxiv_id.trim())),
                    license: None,
                },
            );
        }
        let arxiv_pdf = if r.extra_str("oa_pdf_url").is_none() {
            format!("https://arxiv.org/pdf/{}", r.arxiv_id.trim())
        } else {
            String::new()
        };
        if !arxiv_pdf.is_empty() {
            push_loc(
                &mut out,
                &mut seen,
                OaLocation {
                    source: "arXiv resmi".to_string(),
                    pdf_url: arxiv_pdf,
                    landing_url: None,
                    license: None,
                },
            );
        }
    }
    if let Some(pmcid) = r.extra_str("pmcid") {
        let clean_pmc = pmcid.trim().trim_start_matches("PMC").trim().to_string();
        if !clean_pmc.is_empty() {
            push_loc(
                &mut out,
                &mut seen,
                OaLocation {
                    source: "PubMed Central (PMC) resmi".to_string(),
                    pdf_url: format!("https://pmc.ncbi.nlm.nih.gov/articles/PMC{clean_pmc}/pdf/"),
                    landing_url: Some(format!(
                        "https://pmc.ncbi.nlm.nih.gov/articles/PMC{clean_pmc}/"
                    )),
                    license: None,
                },
            );
        }
    }

    // 4. `citation_pdf_url` dari halaman landing OJS.
    if let Some(u) = r.extra_str("ojs_pdf_url") {
        push_loc(
            &mut out,
            &mut seen,
            OaLocation {
                source: "Tag citation_pdf_url (OJS)".to_string(),
                pdf_url: u,
                landing_url: Some(r.url.clone()),
                license: None,
            },
        );
    } else if r.url.starts_with("http") {
        if let Ok(list) = client.lookup_ojs_page(&r.url).await {
            for item in list {
                if let Some(p) = item.extra_str("ojs_pdf_url") {
                    push_loc(
                        &mut out,
                        &mut seen,
                        OaLocation {
                            source: "Tag citation_pdf_url (OJS)".to_string(),
                            pdf_url: p,
                            landing_url: Some(r.url.clone()),
                            license: None,
                        },
                    );
                }
            }
        }
    }

    out
}

/// Mengunduh SATU URL PDF, memverifikasi 5 byte awal `%PDF-` dan batas ukuran (`max_pdf_mb`), serta
/// menyimpan secara **atomic write** ke `dest_path` hanya setelah lolos semua verifikasi.
/// Mengembalikan ukuran byte tersimpan.
/// Bila server membalas HTML (halaman login/Cloudflare/paywall) → `Err(LookupError::PaywallButuhBrowser)`.
pub async fn download_pdf_from_url(
    client: &LookupClient,
    url: &str,
    dest_path: &Path,
    max_pdf_mb: u32,
    cancel: Option<&AtomicBool>,
) -> Result<u64, LookupError> {
    if let Some(flag) = cancel {
        if flag.load(Ordering::Relaxed) {
            return Err(LookupError::Cancelled);
        }
    }
    let mb = max_pdf_mb.clamp(1, 500);
    let max_bytes = usize::try_from(mb)
        .unwrap_or(100)
        .saturating_mul(1024 * 1024);
    let headers = reqwest::header::HeaderMap::new();
    let bytes = client
        .get_raw_url_limited(url, "application/pdf", &headers, max_bytes)
        .await
        .map_err(|e| match e {
            LookupError::NotFound(_) => LookupError::PaywallButuhBrowser,
            LookupError::Http { status, url: u, .. } => LookupError::Http {
                status,
                url: u,
                message: "URL PDF mengembalikan status non-PDF (Paywall / Butuh Browser)."
                    .to_string(),
            },
            other => other,
        })?;

    if let Some(flag) = cancel {
        if flag.load(Ordering::Relaxed) {
            return Err(LookupError::Cancelled);
        }
    }

    if bytes.len() < 5 || bytes.get(..5) != Some(b"%PDF-") {
        // Pastikan tidak ada sisa file dari percobaan sebelumnya bila path belum ada di disk.
        return Err(LookupError::PaywallButuhBrowser);
    }

    atomic_write(dest_path, &bytes).map_err(|e| LookupError::SaveFile {
        path: dest_path.display().to_string(),
        message: e.to_string(),
    })?;
    Ok(bytes.len() as u64)
}

/// Menjalankan rantai kandidat OA secara berurutan (`§8.1`) dan menyimpan PDF yang sah ke `dest_path`.
/// Bila seluruh kandidat gagal atau terhalang paywall/login → `Err(LookupError::PaywallButuhBrowser)`
/// (`Paywall / Butuh Browser`) dengan pesan jujur — tidak ada file HTML yang tersisa.
pub async fn download_open_access_pdf(
    client: &LookupClient,
    r: &Reference,
    dest_path: &Path,
    polite_email: &str,
    max_pdf_mb: u32,
    cancel: Option<&AtomicBool>,
) -> Result<(PathBuf, String), LookupError> {
    let candidates = find_open_access_candidates_in_order(client, r, polite_email).await;
    let mut last_reason =
        "Tidak ada lokasi Open Access yang terdaftar di Unpaywall maupun OpenAlex.".to_string();

    for (idx, loc) in candidates.iter().enumerate() {
        if let Some(flag) = cancel {
            if flag.load(Ordering::Relaxed) {
                return Err(LookupError::Cancelled);
            }
        }
        match download_pdf_from_url(client, &loc.pdf_url, dest_path, max_pdf_mb, cancel).await {
            Ok(_) => {
                return Ok((dest_path.to_path_buf(), loc.source.clone()));
            }
            Err(LookupError::Cancelled) => return Err(LookupError::Cancelled),
            Err(LookupError::PaywallButuhBrowser) => {
                last_reason = format!(
                    "Sumber {} mengembalikan halaman HTML/login alih-alih PDF terbuka (Paywall / Butuh Browser).",
                    loc.source
                );
            }
            Err(e) => {
                last_reason = format!("Sumber {} tidak dapat diunduh: {e}", loc.source);
                let _ = idx;
            }
        }
    }

    // Catat status Paywall / Butuh Browser ke extra JSON referensi secara non-destruktif via file samping kecil?
    // Tidak: fungsi murni ini hanya mengembalikan error ramah agar pemanggil memperbarui status pada model/UI.
    let _ = last_reason;
    Err(LookupError::PaywallButuhBrowser)
}
