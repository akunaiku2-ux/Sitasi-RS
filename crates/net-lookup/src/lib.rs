//! `sitasirs-net-lookup` — pencarian dan verifikasi metadata akademik dari API resmi (`MASTER_PROMPT.md` §5.3).
//!
//! Prinsip etika & keselamatan:
//! - **Tanpa email pribadi bawaan**: parameter `mailto` / `email` (Unpaywall) hanya dikirim bila pengguna
//!   mengisi di Pengaturan (`AppConfig.polite_pool_email`) dan bukan alamat `example.com` untuk server nyata.
//!   Unpaywall hanya dipanggil bila email valid terisi (`researcher@example.com` boleh untuk mock lokal).
//! - **Rate limiter per host** (`crossref` query ≥ 1,1 detik tanpa email, PubMed ≥ 0,35 detik, arXiv ≥ 3,1 detik)
//!   — diterapkan untuk domain server resmi; **dilewati otomatis untuk `127.0.0.1`/`localhost`** supaya unit test
//!   `wiremock` cepat dan deterministik.
//! - **Backoff + retry** (`429` menghormati `Retry-After`, `500/502/503/504`), timeout bawaan `20 detik`, redirect
//!   dibatasi maksimal `8` lompatan, **batas ukuran respons** JSON/XML/HTML (default 20 MB) dan PDF (default 100 MB).
//! - Tanpa Sci-Hub, tanpa scraping Google Scholar, tanpa mengakali Cloudflare/CAPTCHA/paywall. Respons halaman
//!   login/paywall HTML tidak pernah disimpan sebagai `.pdf` — dikembalikan sebagai `Paywall / Butuh Browser`.

mod oa;
mod ojs;
mod parsers;
mod xml_util;

pub use oa::{
    OaLocation, PaywallStatus, download_open_access_pdf, download_pdf_from_url,
    fetch_unpaywall_pdf_urls, find_open_access_candidates_in_order,
};
pub use ojs::{
    OjsMeta, clean_html_text, decode_html_entities, extract_ojs_meta, ojs_meta_to_reference,
    parse_ojs_landing_html,
};
pub use parsers::{
    best_title_match, extract_year_and_pages_from_openalex_date, merge_missing_fields,
    parse_arxiv_atom, parse_crossref_work, parse_datacite_item, parse_google_books_isbn,
    parse_openalex_work, parse_openlibrary_isbn, parse_pubmed_xml, parse_semantic_scholar_paper,
};
pub use xml_util::parse_csl_date_parts;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT};
use reqwest::redirect::Policy;
use serde_json::Value;
use sitasirs_core_model::{MetadataSource, Reference};
use sitasirs_id_norm::{normalize_arxiv_id, normalize_doi, normalize_isbn, normalize_pmid};
use sitasirs_storage::sha256_hex;
use thiserror::Error;

/// User-Agent resmi SitasiRS (`{AppName}/{version}`), tanpa email di dalamnya kecuali ditambahkan opsional.
pub const SITASIRS_USER_AGENT: &str = concat!("SitasiRS/", env!("CARGO_PKG_VERSION"));

pub const DEFAULT_CROSSREF_BASE: &str = "https://api.crossref.org";
pub const DEFAULT_DATACITE_BASE: &str = "https://api.datacite.org";
pub const DEFAULT_OPENALEX_BASE: &str = "https://api.openalex.org";
pub const DEFAULT_UNPAYWALL_BASE: &str = "https://api.unpaywall.org/v2";
pub const DEFAULT_PUBMED_BASE: &str = "https://eutils.ncbi.nlm.nih.gov/entrez/eutils";
pub const DEFAULT_ARXIV_BASE: &str = "https://export.arxiv.org/api/query";
pub const DEFAULT_S2_BASE: &str = "https://api.semanticscholar.org/graph/v1";
pub const DEFAULT_OPENLIBRARY_BASE: &str = "https://openlibrary.org/search.json";
pub const DEFAULT_GOOGLEBOOKS_BASE: &str = "https://www.googleapis.com/books/v1/volumes";

/// Pengaturan endpoint (default = URL server resmi; dapat diarahkan ke server mock `http://127.0.0.1:<port>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupEndpoints {
    pub crossref_base: String,
    pub datacite_base: String,
    pub openalex_base: String,
    pub unpaywall_base: String,
    pub pubmed_base: String,
    pub arxiv_base: String,
    pub semantic_scholar_base: String,
    pub openlibrary_base: String,
    pub googlebooks_base: String,
}

impl Default for LookupEndpoints {
    fn default() -> Self {
        Self {
            crossref_base: DEFAULT_CROSSREF_BASE.to_string(),
            datacite_base: DEFAULT_DATACITE_BASE.to_string(),
            openalex_base: DEFAULT_OPENALEX_BASE.to_string(),
            unpaywall_base: DEFAULT_UNPAYWALL_BASE.to_string(),
            pubmed_base: DEFAULT_PUBMED_BASE.to_string(),
            arxiv_base: DEFAULT_ARXIV_BASE.to_string(),
            semantic_scholar_base: DEFAULT_S2_BASE.to_string(),
            openlibrary_base: DEFAULT_OPENLIBRARY_BASE.to_string(),
            googlebooks_base: DEFAULT_GOOGLEBOOKS_BASE.to_string(),
        }
    }
}

/// Konfigurasi opsional klien (`AppConfig` dapat disalin ke sini tanpa menyimpan kunci di log).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupCredentials {
    pub polite_pool_email: String,
    pub openalex_api_key: String,
    pub semantic_scholar_api_key: String,
}

#[derive(Debug, Error)]
pub enum LookupError {
    #[error("Klien HTTP tidak dapat dibuat: {0}")]
    ClientBuild(String),
    #[error("Identifer '{input}' tidak valid untuk jenis '{kind}'")]
    InvalidIdentifier { kind: &'static str, input: String },
    #[error("HTTP {status} dari {url}: {message}")]
    Http {
        status: u16,
        url: String,
        message: String,
    },
    #[error("Gagal terhubung ke layanan referensi ({url}): {message}")]
    Network { url: String, message: String },
    #[error("Respons dari {url} terlalu besar (batas {max_mb} MB)")]
    ResponseTooLarge { url: String, max_mb: u32 },
    #[error("Data dari layanan referensi tidak dapat dibaca: {message}")]
    Parse { message: String },
    #[error("Metadata tidak ditemukan untuk '{0}' di layanan yang dikonfigurasi")]
    NotFound(String),
    #[error(
        "Akses penuh terkunci Paywall / Butuh Browser (tidak ada PDF Open Access legal yang tersedia)"
    )]
    PaywallButuhBrowser,
    #[error(
        "Berkas yang diunduh dari '{url}' bukan PDF sah (bukan `%PDF-`) atau PDF korup — dibatalkan demi keamanan."
    )]
    NotValidPdfDownloaded { url: String },
    #[error("Unduh PDF dibatalkan oleh pengguna.")]
    Cancelled,
    #[error("Gagal menyimpan PDF ke '{path}': {message}")]
    SaveFile { path: String, message: String },
}

/// Jenis cache lokal disk sederhana (`cache/net_<sha256>.json`) untuk menghemat kuota API.
fn cache_key(prefix: &str, identifier: &str) -> String {
    format!("{prefix}_{}", sha256_hex(identifier.as_bytes()))
}

struct HttpClientInner {
    client: reqwest::Client,
    credentials: LookupCredentials,
    endpoints: LookupEndpoints,
    rate_last_slot: Mutex<HashMap<String, Instant>>,
    cache_dir: Option<std::path::PathBuf>,
    max_response_mb: u32,
    max_retries: u32,
}

/// Klien lookup akademik (bisa di-`clone()` murah karena memakai `Arc` internal).
#[derive(Clone)]
pub struct LookupClient {
    inner: Arc<HttpClientInner>,
}

impl std::fmt::Debug for LookupClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LookupClient")
            .field("endpoints", &self.inner.endpoints)
            .field("max_response_mb", &self.inner.max_response_mb)
            .field("max_retries", &self.inner.max_retries)
            .finish()
    }
}

fn clean_email(email: &str) -> Option<String> {
    let t = email.trim();
    if t.is_empty() || !t.contains('@') || t.chars().any(char::is_whitespace) {
        return None;
    }
    let domain_ok = t
        .split('@')
        .nth(1)
        .is_some_and(|d| !d.is_empty() && d.contains('.'));
    if domain_ok { Some(t.to_string()) } else { None }
}

fn is_example_email(email: &str) -> bool {
    let lower = email.to_ascii_lowercase();
    lower.ends_with("@example.com")
        || lower.ends_with("@example.org")
        || lower.ends_with("@example.net")
}

/// Menentukan apakah email boleh dikirim ke server Unpaywall API asli (`example.com` RFC 2606 ditolak
/// di server nyata, tetapi diizinkan ketika endpoint diarahkan ke mock lokal `127.0.0.1`).
pub fn unpaywall_email_for_server(email: &str, unpaywall_base: &str) -> Option<String> {
    let clean = clean_email(email)?;
    let is_mock_host = unpaywall_base.contains("127.0.0.1") || unpaywall_base.contains("localhost");
    if !is_mock_host && is_example_email(&clean) {
        return None;
    }
    Some(clean)
}

/// Interval minimum per host produksi (`MASTER_PROMPT.md` §5.3 & RESEARCH_LOG.md).
pub fn minimum_interval_ms_for_host(host: &str, path: &str) -> u64 {
    let h = host.to_ascii_lowercase();
    if h == "api.crossref.org" {
        if path.starts_with("/works/") {
            230
        } else {
            // 1 query/s secara publik tanpa polite pool.
            1_100
        }
    } else if h == "export.arxiv.org" {
        3_100
    } else if h.ends_with("ncbi.nlm.nih.gov") {
        350
    } else if h == "api.semanticscholar.org" {
        1_100
    } else if h == "api.openalex.org" {
        150
    } else {
        200
    }
}

impl LookupClient {
    pub fn new(
        credentials: LookupCredentials,
        data_cache_dir: Option<&Path>,
    ) -> Result<Self, LookupError> {
        Self::with_endpoints(
            credentials,
            LookupEndpoints::default(),
            data_cache_dir,
            None,
            None,
        )
    }

    pub fn with_endpoints(
        credentials: LookupCredentials,
        endpoints: LookupEndpoints,
        cache_dir: Option<&Path>,
        max_http_response_mb: Option<u32>,
        timeout_seconds: Option<u64>,
    ) -> Result<Self, LookupError> {
        let timeout = Duration::from_secs(timeout_seconds.unwrap_or(20).clamp(2, 120));
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(10))
            .redirect(Policy::limited(8))
            .user_agent(SITASIRS_USER_AGENT)
            .build()
            .map_err(|e| LookupError::ClientBuild(e.to_string()))?;
        Ok(Self {
            inner: Arc::new(HttpClientInner {
                client,
                credentials,
                endpoints,
                rate_last_slot: Mutex::new(HashMap::new()),
                cache_dir: cache_dir.map(Path::to_path_buf),
                max_response_mb: max_http_response_mb.unwrap_or(20).clamp(1, 64),
                max_retries: 3,
            }),
        })
    }

    pub fn endpoints(&self) -> &LookupEndpoints {
        &self.inner.endpoints
    }

    pub fn credentials(&self) -> &LookupCredentials {
        &self.inner.credentials
    }

    /// Mengubah klien ke kumpulan endpoint lain (dipakai test `wiremock` tanpa membangun ulang client HTTP).
    pub fn cloned_with_endpoints(&self, endpoints: LookupEndpoints) -> Result<Self, LookupError> {
        Self::with_endpoints(
            self.inner.credentials.clone(),
            endpoints,
            self.inner.cache_dir.as_deref(),
            Some(self.inner.max_response_mb),
            None,
        )
    }

    pub(crate) fn creds(&self) -> &LookupCredentials {
        &self.inner.credentials
    }

    pub(crate) fn endpoints_ref(&self) -> &LookupEndpoints {
        &self.inner.endpoints
    }

    pub(crate) fn is_local_mock(&self, url: &str) -> bool {
        url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
            .is_some_and(|h| h == "127.0.0.1" || h == "localhost" || h == "::1")
    }

    pub(crate) async fn apply_rate_limit(&self, url: &str) {
        if self.is_local_mock(url) {
            return;
        }
        let Ok(parsed) = url::Url::parse(url) else {
            return;
        };
        let host = parsed.host_str().unwrap_or("").to_string();
        if host.is_empty() {
            return;
        }
        let path = parsed.path().to_string();
        let interval_ms = minimum_interval_ms_for_host(&host, &path);
        let wait_dur = {
            let mut guard = self
                .inner
                .rate_last_slot
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let now = Instant::now();
            let next_free = guard.get(&host).copied().unwrap_or(now);
            let start = if next_free > now { next_free } else { now };
            let dur = start.saturating_duration_since(now);
            guard.insert(host, start + Duration::from_millis(interval_ms));
            dur
        };
        if !wait_dur.is_zero() {
            tokio::time::sleep(wait_dur).await;
        }
    }

    fn extra_headers(&self, url: &str, accept: &str) -> HeaderMap {
        let mut map = HeaderMap::new();
        if let Ok(v) = HeaderValue::from_str(accept) {
            map.insert(ACCEPT, v);
        }
        let ua = if let Some(email) = clean_email(&self.creds().polite_pool_email) {
            if !is_example_email(&email) || self.is_local_mock(url) {
                format!("{SITASIRS_USER_AGENT} (mailto:{email}; Rust)")
            } else {
                format!("{SITASIRS_USER_AGENT} (Rust)")
            }
        } else {
            format!("{SITASIRS_USER_AGENT} (Rust)")
        };
        if let Ok(v) = HeaderValue::from_str(&ua) {
            map.insert(USER_AGENT, v);
        }
        let parsed_url = url::Url::parse(url).ok();
        let host_low = parsed_url
            .as_ref()
            .and_then(url::Url::host_str)
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        let path_str = parsed_url
            .as_ref()
            .map(url::Url::path)
            .unwrap_or_default();
        let is_local = host_low == "127.0.0.1" || host_low == "localhost";

        // OpenAlex API key: hanya kirim ke host `api.openalex.org` (atau mock lokal `/openalex`).
        let key = self.creds().openalex_api_key.trim();
        let is_openalex_target = host_low == "api.openalex.org"
            || (is_local && path_str.contains("/openalex"));
        if !key.is_empty() && is_openalex_target {
            if let Ok(v) = HeaderValue::from_str(&format!("Bearer {key}")) {
                map.insert(AUTHORIZATION, v);
            }
        }
        // Semantic Scholar API key: hanya kirim ke host `api.semanticscholar.org` (atau mock lokal)
        // agar kunci tidak pernah bocor ke halaman penerbit/OJS yang path-nya kebetulan memuat `/paper/`.
        let s2 = self.creds().semantic_scholar_api_key.trim();
        let is_s2_target = host_low == "api.semanticscholar.org"
            || (is_local && path_str.contains("/paper/"));
        if !s2.is_empty() && is_s2_target {
            if let Ok(name) = "x-api-key".parse::<reqwest::header::HeaderName>() {
                if let Ok(v) = HeaderValue::from_str(s2) {
                    map.insert(name, v);
                }
            }
        }
        map
    }

    fn read_cache_json(&self, key: &str) -> Option<Value> {
        let dir = self.inner.cache_dir.as_ref()?;
        let path = dir.join(format!("{key}.json"));
        let bytes = std::fs::read(path).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn write_cache_json(&self, key: &str, value: &Value) {
        if let Some(dir) = &self.inner.cache_dir {
            let _ = std::fs::create_dir_all(dir);
            if let Ok(text) = serde_json::to_string(value) {
                let path = dir.join(format!("{key}.json"));
                let tmp = path.with_extension("json.tmp");
                if std::fs::write(&tmp, text.as_bytes()).is_ok() {
                    if std::fs::rename(&tmp, &path).is_err() {
                        let _ = std::fs::write(&path, text.as_bytes())
                            .or_else(|_| std::fs::remove_file(&tmp));
                    }
                }
            }
        }
    }

    /// Permintaan HTTP GET berikut rate-limit, retry (429/5xx menghormati `Retry-After`), timeout, dan
    /// pemeriksaan batas ukuran respons. Mengembalikan byte mentah dan status OK.
    pub async fn get_bytes_limited(&self, url: &str, accept: &str) -> Result<Vec<u8>, LookupError> {
        let max_bytes = usize::try_from(self.inner.max_response_mb)
            .unwrap_or(20)
            .saturating_mul(1024 * 1024);
        self.get_raw_url_limited(url, accept, &self.extra_headers(url, accept), max_bytes)
            .await
    }

    pub(crate) async fn get_raw_url_limited(
        &self,
        url: &str,
        accept: &str,
        headers: &HeaderMap,
        max_bytes: usize,
    ) -> Result<Vec<u8>, LookupError> {
        let max_mb = u32::try_from(max_bytes / (1024 * 1024))
            .unwrap_or(u32::MAX)
            .max(1);
        let mut last_err: Option<LookupError> = None;

        for attempt in 0..=self.inner.max_retries {
            self.apply_rate_limit(url).await;
            let mut req = self
                .inner
                .client
                .get(url)
                .headers(headers.clone())
                .header(ACCEPT, accept);
            if self.is_local_mock(url) {
                // Permintaan tambahan eksplisit di mock agar mudah diperiksa oleh test wiremock.
                req = req.header("X-SitasiRS-Attempt", attempt.to_string());
            }

            match req.send().await {
                Ok(mut resp) => {
                    let status = resp.status().as_u16();
                    if status == 429 || status >= 500 {
                        let wait = retry_delay_after(&resp, attempt);
                        last_err = Some(LookupError::Http {
                            status,
                            url: url.to_string(),
                            message: "Layanan sedang sibuk atau membatasi laju (akan dicoba ulang bila jatah retry ada)."
                                .to_string(),
                        });
                        if attempt < self.inner.max_retries {
                            tokio::time::sleep(wait).await;
                            continue;
                        }
                    }

                    if status == 404 {
                        return Err(LookupError::NotFound(url.to_string()));
                    }
                    if status >= 400 {
                        let snippet = read_response_limited(&mut resp, 2048)
                            .await
                            .unwrap_or_default();
                        let msg = String::from_utf8_lossy(&snippet)
                            .chars()
                            .take(300)
                            .collect::<String>();
                        return Err(LookupError::Http {
                            status,
                            url: url.to_string(),
                            message: msg,
                        });
                    }

                    if let Some(len) = resp.content_length() {
                        if len > max_bytes as u64 {
                            return Err(LookupError::ResponseTooLarge {
                                url: url.to_string(),
                                max_mb,
                            });
                        }
                    }

                    let data = match read_response_limited(&mut resp, max_bytes).await {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    return Ok(data);
                }
                Err(e) => {
                    last_err = Some(LookupError::Network {
                        url: url.to_string(),
                        message: e.to_string(),
                    });
                    if attempt < self.inner.max_retries {
                        let backoff =
                            Duration::from_millis(400_u64.saturating_mul(1_u64 << attempt.min(4)));
                        tokio::time::sleep(backoff).await;
                        continue;
                    }
                }
            }
        }
        Err(last_err.unwrap_or_else(|| LookupError::Network {
            url: url.to_string(),
            message: "Permintaan jaringan gagal tanpa pesan detail".to_string(),
        }))
    }

    pub(crate) async fn get_json_value(
        &self,
        url: &str,
        cache_key_str: Option<&str>,
    ) -> Result<Value, LookupError> {
        if let Some(key) = cache_key_str {
            if let Some(cached) = self.read_cache_json(key) {
                return Ok(cached);
            }
        }
        let bytes = self.get_bytes_limited(url, "application/json").await?;
        let val: Value = serde_json::from_slice(&bytes).map_err(|e| LookupError::Parse {
            message: format!("JSON tidak valid: {e}"),
        })?;
        if let Some(key) = cache_key_str {
            self.write_cache_json(key, &val);
        }
        Ok(val)
    }

    /// Mencari metadata artikel berdasarkan DOI. Urutan prioritas:
    /// 1. Crossref `/works/{doi}` (paling akurat untuk artikel jurnal, konferensi, buku, bab).
    /// 2. DataCite `/dois/{doi}` bila Crossref 404 atau tipe dataset/software (termasuk DOI Zenodo/figshare).
    pub async fn lookup_by_doi(&self, raw_doi: &str) -> Result<Reference, LookupError> {
        let doi = normalize_doi(raw_doi).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "doi",
            input: raw_doi.to_string(),
        })?;

        let mut cr_url = format!(
            "{}/works/{}",
            self.endpoints_ref().crossref_base.trim_end_matches('/'),
            encode_path_segment(&doi)
        );
        if let Some(email) = clean_email(&self.creds().polite_pool_email) {
            if !is_example_email(&email) || self.is_local_mock(&cr_url) {
                cr_url.push_str(&format!("?mailto={}", encode_query_value(&email)));
            }
        }
        let ck = cache_key("crossref_doi", &doi);
        match self.get_json_value(&cr_url, Some(&ck)).await {
            Ok(v) => {
                if let Some(msg) = v.get("message") {
                    if let Ok(r) = parse_crossref_work(msg) {
                        return Ok(r);
                    }
                }
                if let Ok(r) = parse_crossref_work(&v) {
                    return Ok(r);
                }
            }
            Err(LookupError::NotFound(_)) => {}
            Err(e) => {
                // Bila layanan non-respons namun DataCite bisa dicoba untuk dataset: coba fallback DataCite di bawah.
                let dc_fallback = self.lookup_datacite_doi(&doi).await;
                if let Ok(mut r) = dc_fallback {
                    r.verification_status = sitasirs_core_model::VerificationStatus::NeedsReview;
                    r.set_extra_str("crossref_gagal_ditangani_datacite", &e.to_string());
                    return Ok(r);
                }
                return Err(e);
            }
        }

        self.lookup_datacite_doi(&doi).await
    }

    pub async fn lookup_datacite_doi(&self, doi: &str) -> Result<Reference, LookupError> {
        let url = format!(
            "{}/dois/{}",
            self.endpoints_ref().datacite_base.trim_end_matches('/'),
            encode_path_segment(doi)
        );
        let v = self.get_json_value(&url, None).await?;
        let attrs = v.get("data").unwrap_or(&v);
        parse_datacite_item(attrs)
    }

    /// Menggabungkan data OpenAlex (abstrak `abstract_inverted_index`, OA PDF URL, penanda retracted)
    /// ke referensi yang sudah didapat dari Crossref tanpa menghapus field yang sudah terisi baik.
    pub async fn enrich_with_openalex(&self, r: &mut Reference) -> Result<(), LookupError> {
        let data = if let Some(d) = normalize_doi(&r.doi) {
            let key = cache_key("openalex_doi", &d);
            let mut url = format!(
                "{}/works/https://doi.org/{}",
                self.endpoints_ref().openalex_base.trim_end_matches('/'),
                encode_path_segment(&d)
            );
            let k = self.creds().openalex_api_key.trim();
            if !k.is_empty() {
                url.push_str(&format!("?api_key={}", encode_query_value(k)));
            }
            self.get_json_value(&url, Some(&key)).await?
        } else {
            let list = self.search_openalex_by_title(&r.title).await?;
            list.into_iter()
                .next()
                .ok_or_else(|| LookupError::NotFound(r.title.clone()))?
        };

        if let Ok(oa_ref) = parse_openalex_work(&data) {
            merge_missing_fields(r, &oa_ref);
            if oa_ref.retraction_status != sitasirs_core_model::RetractionStatus::None {
                r.retraction_status = oa_ref.retraction_status;
                r.retraction_note = oa_ref.retraction_note.clone();
            }
        }
        Ok(())
    }

    pub async fn lookup_openalex_by_doi(&self, raw_doi: &str) -> Result<Reference, LookupError> {
        let d = normalize_doi(raw_doi).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "doi",
            input: raw_doi.to_string(),
        })?;
        let mut url = format!(
            "{}/works/https://doi.org/{}",
            self.endpoints_ref().openalex_base.trim_end_matches('/'),
            encode_path_segment(&d)
        );
        let key_str = self.creds().openalex_api_key.trim();
        if !key_str.is_empty() {
            url.push_str(&format!("?api_key={}", encode_query_value(key_str)));
        }
        let v = self.get_json_value(&url, None).await?;
        parse_openalex_work(&v)
    }

    async fn search_openalex_by_title(&self, title: &str) -> Result<Vec<Value>, LookupError> {
        let mut url = format!(
            "{}/works?search={}&per-page=5",
            self.endpoints_ref().openalex_base.trim_end_matches('/'),
            encode_query_value(title)
        );
        let key_str = self.creds().openalex_api_key.trim();
        if !key_str.is_empty() {
            url.push_str(&format!("&api_key={}", encode_query_value(key_str)));
        }
        let v = self.get_json_value(&url, None).await?;
        Ok(v.get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default())
    }

    pub async fn lookup_by_isbn(&self, raw_isbn: &str) -> Result<Reference, LookupError> {
        let isbn = normalize_isbn(raw_isbn).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "isbn",
            input: raw_isbn.to_string(),
        })?;

        // Open Library terlebih dahulu (bebas API key).
        let ol_url = format!(
            "{}?isbn={}",
            self.endpoints_ref().openlibrary_base,
            encode_query_value(&isbn)
        );
        if let Ok(val) = self.get_json_value(&ol_url, None).await {
            if let Ok(r) = parse_openlibrary_isbn(&val) {
                return Ok(r);
            }
        }

        // Fallback Google Books `q=isbn:{isbn}`.
        let gb_url = format!(
            "{}?q=isbn:{}",
            self.endpoints_ref().googlebooks_base,
            encode_query_value(&isbn)
        );
        let gb_val = self.get_json_value(&gb_url, None).await?;
        parse_google_books_isbn(&gb_val)
    }

    pub async fn lookup_by_pmid(&self, raw_pmid: &str) -> Result<Reference, LookupError> {
        let pmid = normalize_pmid(raw_pmid).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "pmid",
            input: raw_pmid.to_string(),
        })?;
        let mut url = format!(
            "{}/efetch.fcgi?db=pubmed&id={}&retmode=xml&tool=SitasiRS",
            self.endpoints_ref().pubmed_base.trim_end_matches('/'),
            encode_query_value(&pmid)
        );
        if let Some(email) = clean_email(&self.creds().polite_pool_email) {
            if !email.to_ascii_lowercase().ends_with("@example.com") || self.is_local_mock(&url) {
                url.push_str(&format!("&email={}", encode_query_value(&email)));
            }
        }
        let bytes = self
            .get_bytes_limited(&url, "application/xml, text/xml")
            .await?;
        let xml = String::from_utf8_lossy(&bytes).into_owned();
        let list = parse_pubmed_xml(&xml)?;
        list.into_iter()
            .next()
            .ok_or_else(|| LookupError::NotFound(format!("PMID {pmid}")))
    }

    pub async fn lookup_by_arxiv_id(&self, raw_arxiv: &str) -> Result<Reference, LookupError> {
        let id = normalize_arxiv_id(raw_arxiv).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "arxiv",
            input: raw_arxiv.to_string(),
        })?;
        let url = format!(
            "{}?id_list={}",
            self.endpoints_ref().arxiv_base,
            encode_query_value(&id)
        );
        let bytes = self
            .get_bytes_limited(&url, "application/atom+xml, application/xml")
            .await?;
        let xml = String::from_utf8_lossy(&bytes).into_owned();
        let mut list = parse_arxiv_atom(&xml)?;
        list.pop()
            .ok_or_else(|| LookupError::NotFound(format!("arXiv {id}")))
    }

    pub async fn lookup_by_semantic_scholar_doi(
        &self,
        raw_doi: &str,
    ) -> Result<Reference, LookupError> {
        let d = normalize_doi(raw_doi).ok_or_else(|| LookupError::InvalidIdentifier {
            kind: "doi",
            input: raw_doi.to_string(),
        })?;
        let fields = "title,authors,year,venue,externalIds,abstract,openAccessPdf,publicationTypes,isOpenAccess";
        let url = format!(
            "{}/paper/DOI:{}?fields={}",
            self.endpoints_ref()
                .semantic_scholar_base
                .trim_end_matches('/'),
            encode_query_value(&d),
            fields
        );
        let v = self.get_json_value(&url, None).await?;
        parse_semantic_scholar_paper(&v)
    }

    /// Mencari kandidat referensi berdasarkan judul (dipakai untuk PDF tanpa DOI, teks OJS, atau
    /// pencarian cepat pengguna).
    pub async fn search_by_title(
        &self,
        title: &str,
        limit: usize,
    ) -> Result<Vec<Reference>, LookupError> {
        let q = title.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let lim = limit.clamp(1, 20);
        let mut params = vec![
            ("query.bibliographic", q.to_string()),
            ("rows", lim.to_string()),
        ];
        if let Some(email) = clean_email(&self.creds().polite_pool_email) {
            if !email.to_ascii_lowercase().ends_with("@example.com")
                || self.is_local_mock(&self.endpoints_ref().crossref_base)
            {
                params.push(("mailto", email));
            }
        }
        let qs = params
            .into_iter()
            .map(|(k, v)| format!("{}={}", k, encode_query_value(&v)))
            .collect::<Vec<_>>()
            .join("&");
        let url = format!(
            "{}/works?{}",
            self.endpoints_ref().crossref_base.trim_end_matches('/'),
            qs
        );
        let bytes = self.get_bytes_limited(&url, "application/json").await?;
        let val: Value = serde_json::from_slice(&bytes).map_err(|e| LookupError::Parse {
            message: format!("JSON Crossref tidak valid: {e}"),
        })?;
        let items = val
            .get("message")
            .and_then(|m| m.get("items"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut out = Vec::new();
        for it in items {
            if let Ok(r) = parse_crossref_work(&it) {
                out.push(r);
            }
        }
        Ok(out)
    }

    pub async fn lookup_ojs_page(&self, url: &str) -> Result<Vec<Reference>, LookupError> {
        let bytes = self
            .get_bytes_limited(url, "text/html, application/xhtml+xml")
            .await?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        Ok(parse_ojs_landing_html(&html, url))
    }
}

fn encode_path_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'(' | b')' | b':')
        {
            out.push(char::from(*b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn encode_query_value(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(*b));
        } else if *b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn retry_delay_after(resp: &reqwest::Response, attempt: u32) -> Duration {
    if let Some(h) = resp.headers().get(reqwest::header::RETRY_AFTER) {
        if let Ok(s) = h.to_str() {
            let t = s.trim();
            if let Ok(secs) = t.parse::<u64>() {
                // Retry-After: 0 berarti tidak perlu menunggu (dipakai juga di test wiremock).
                return Duration::from_secs(secs.min(30));
            }
        }
    }
    let base = 300_u64.saturating_mul(1_u64 << attempt.min(3));
    Duration::from_millis(base.min(4_000))
}

async fn read_response_limited(
    resp: &mut reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, LookupError> {
    let url = resp.url().to_string();
    let max_mb = u32::try_from(max_bytes / (1024 * 1024))
        .unwrap_or(u32::MAX)
        .max(1);
    let mut buf: Vec<u8> = Vec::with_capacity(max_bytes.min(256 * 1024));
    loop {
        match resp.chunk().await {
            Ok(Some(chunk)) => {
                if buf.len().saturating_add(chunk.len()) > max_bytes {
                    return Err(LookupError::ResponseTooLarge {
                        url: url.clone(),
                        max_mb,
                    });
                }
                buf.extend_from_slice(&chunk);
            }
            Ok(None) => break,
            Err(e) => {
                return Err(LookupError::Network {
                    url,
                    message: format!("Gagal membaca potongan respons: {e}"),
                });
            }
        }
    }
    Ok(buf)
}

/// Hasil gabungan `lookup_with_identifier` otomatis: mengenali DOI, ISBN, PMID, atau arXiv ID dari string
/// input (mendukung URL `https://doi.org/...`, `https://pubmed.ncbi.nlm.nih.gov/...`, `arXiv:...`).
pub enum IdentifierKind {
    Doi(String),
    Isbn(String),
    Pmid(String),
    Arxiv(String),
}

pub fn detect_identifier_input(raw: &str) -> Option<IdentifierKind> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    // 1. DOI eksplisit / URL doi.org.
    if let Some(d) = normalize_doi(trimmed) {
        // Pastikan bukan hanya kebetulan kata biasa: DOI valid selalu dimulai `10.` dan punya `/`.
        return Some(IdentifierKind::Doi(d));
    }
    // 2. arXiv bila mengandung pola arxiv / penanda arXiv atau format modern polos `YYMM.NNNN(N)(vN)?`.
    let low = trimmed.to_ascii_lowercase();
    let looks_like_bare_arxiv = {
        let base = low
            .split_once('v')
            .map(|(l, r)| {
                if !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()) {
                    l
                } else {
                    low.as_str()
                }
            })
            .unwrap_or(low.as_str());
        if let Some((ym, seq)) = base.split_once('.') {
            ym.len() == 4
                && ym.bytes().all(|b| b.is_ascii_digit())
                && (4..=5).contains(&seq.len())
                && seq.bytes().all(|b| b.is_ascii_digit())
        } else {
            false
        }
    };
    if low.contains("arxiv") || looks_like_bare_arxiv {
        if let Some(a) = normalize_arxiv_id(trimmed) {
            return Some(IdentifierKind::Arxiv(a));
        }
    }
    // 3. ISBN (10 atau 13 digit setelah dibersihkan tanda hubung, minimal mengandung 'ISBN' atau panjang tepat 10/13).
    if let Some(isbn) = normalize_isbn(trimmed) {
        let digit_count = trimmed.chars().filter(|c| c.is_ascii_digit()).count();
        if low.contains("isbn") || digit_count == 13 || (digit_count == 10 && trimmed.len() <= 22) {
            return Some(IdentifierKind::Isbn(isbn));
        }
    }
    // 4. PMID (URL pubmed.ncbi.nlm.nih.gov atau prefix PMID: atau angka 5–9 digit murni).
    if let Some(p) = normalize_pmid(trimmed) {
        if low.contains("pmid")
            || low.contains("pubmed")
            || trimmed.chars().all(|c| c.is_ascii_digit())
        {
            if p.len() >= 4 {
                return Some(IdentifierKind::Pmid(p));
            }
        }
    }
    None
}

impl LookupClient {
    pub async fn lookup_identifier(&self, raw: &str) -> Result<Reference, LookupError> {
        match detect_identifier_input(raw) {
            Some(IdentifierKind::Doi(d)) => self.lookup_by_doi(&d).await,
            Some(IdentifierKind::Isbn(i)) => self.lookup_by_isbn(&i).await,
            Some(IdentifierKind::Pmid(p)) => self.lookup_by_pmid(&p).await,
            Some(IdentifierKind::Arxiv(a)) => self.lookup_by_arxiv_id(&a).await,
            None => {
                // Anggap input sebagai judul untuk pencarian judul bila panjang memadai.
                if raw.split_whitespace().count() >= 2 {
                    let mut list = self.search_by_title(raw, 1).await?;
                    if let Some(r) = list.pop() {
                        return Ok(r);
                    }
                }
                Err(LookupError::InvalidIdentifier {
                    kind: "identifier (DOI/ISBN/PMID/arXiv)",
                    input: raw.to_string(),
                })
            }
        }
    }

    /// Lookup metadata lengkap satu referensi (Crossref/DataCite + opsional enrich OpenAlex bila `enrich_oa` true).
    /// Hanya pencocokan melalui pengenal resmi (DOI/ISBN/PMID/arXiv) yang langsung berstatus `Verified`;
    /// pencarian judul *fuzzy* berstatus `NeedsReview` agar pengguna tetap mengonfirmasi.
    pub async fn lookup_complete(
        &self,
        raw: &str,
        enrich_oa: bool,
    ) -> Result<Reference, LookupError> {
        let is_identifier = detect_identifier_input(raw).is_some();
        let mut r = self.lookup_identifier(raw).await?;
        r.verification_status = if is_identifier {
            sitasirs_core_model::VerificationStatus::Verified
        } else {
            sitasirs_core_model::VerificationStatus::NeedsReview
        };
        if enrich_oa && r.metadata_source == MetadataSource::Crossref {
            let _ = self.enrich_with_openalex(&mut r).await;
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests;
