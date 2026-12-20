//! Integrasi `pdfium-render`: pada Windows PDFium **tertaut statis** langsung ke `SitasiRS.exe`
//! (portable satu file `.exe`, tanpa `pdfium.dll` di samping executable), sedangkan pada Linux/non-Windows
//! `libpdfium.so` dimuat secara dinamis (`pdfium.dll`/`libpdfium.so` bila dicari manual lewat `find_pdfium_library_in_dir`).
//!
//! Menggunakan `OnceLock` global karena `pdfium-render` hanya mengizinkan satu binding aktif per proses
//! (lihat `BINDINGS` di source `pdfium-render`). Fitur `thread_safe` aktif di workspace sehingga `Pdfium`
//! aman dibagi ke thread pemindaian PDF (`Mutex` tidak diperlukan di sekitar binding, tetapi pemakaian
//! dokumen selalu dibatasi dalam satu pemanggilan fungsi).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use pdfium_render::prelude::{PdfDocumentMetadataTagType, Pdfium};

use crate::{PdfError, sha256_hex};

/// Bitmap RGBA mentah hasil render PDFium (bisa langsung dijadikan `egui::ColorImage` tanpa crate `image`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedBitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub page_index: u32,
}

pub struct RawPdfiumData {
    pub page_count: u32,
    pub info_title: Option<String>,
    pub info_author: Option<String>,
    pub info_subject: Option<String>,
    pub info_keywords: Option<String>,
    pub text_page_1: String,
    pub text_page_2: String,
    pub link_urls: Vec<String>,
}

static GLOBAL_PDFIUM: OnceLock<Arc<Pdfium>> = OnceLock::new();
static BIND_MUTEX: Mutex<()> = Mutex::new(());

/// Mencari lokasi library dinamis Pdfium (`libpdfium.so` di Linux, `pdfium.dll` pada paket lama Windows)
/// di direktori executable maupun subfolder umum. Pada Windows build saat ini PDFium sudah statis di dalam
/// `.exe` sehingga fungsi ini tidak dipakai `global_pdfium()` (tersedia untuk pemeriksaan diagnostik).
pub fn find_pdfium_library_in_dir(dir: &Path) -> Option<PathBuf> {
    for name in ["libpdfium.so", "pdfium.dll", "libpdfium.dylib"] {
        let primary = dir.join(name);
        if primary.is_file() {
            return Some(primary);
        }
        for sub in ["bin", "lib", "deps"] {
            let cand = dir.join(sub).join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn candidate_library_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            paths.push(Pdfium::pdfium_platform_library_name_at_path(dir));
            paths.push(dir.join("bin").join(Pdfium::pdfium_platform_library_name()));
            // Direktori induk target/debug (karena test berada di target/debug/deps/test.exe).
            if let Some(target_prof) = dir.parent() {
                paths.push(Pdfium::pdfium_platform_library_name_at_path(target_prof));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(Pdfium::pdfium_platform_library_name_at_path(&cwd));
        paths.push(Pdfium::pdfium_platform_library_name_at_path(
            &cwd.join("target"),
        ));
        paths.push(Pdfium::pdfium_platform_library_name_at_path(
            &cwd.join("target/debug"),
        ));
        paths.push(Pdfium::pdfium_platform_library_name_at_path(
            &cwd.join("target/release"),
        ));
    }
    paths
}

/// Mendapatkan instance `Pdfium` bersama global:
/// - **Windows**: mengikat ke PDFium yang sudah tertaut statis ke executable (`bind_to_statically_linked_library()`).
/// - **Non-Windows (mis. Ubuntu CI)**: memuat `libpdfium.so` dari direktori executable / target (bblanchon),
///   lalu fallback ke dynamic loader sistem (`bind_to_system_library()`).
pub fn global_pdfium() -> Result<Arc<Pdfium>, PdfError> {
    if let Some(p) = GLOBAL_PDFIUM.get() {
        return Ok(Arc::clone(p));
    }
    let _guard = BIND_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = GLOBAL_PDFIUM.get() {
        return Ok(Arc::clone(p));
    }

    #[cfg(windows)]
    {
        match Pdfium::bind_to_statically_linked_library() {
            Ok(bindings) => {
                let inst = Arc::new(Pdfium::new(bindings));
                let _ = GLOBAL_PDFIUM.set(Arc::clone(&inst));
                if let Some(inst_ref) = GLOBAL_PDFIUM.get() {
                    return Ok(Arc::clone(inst_ref));
                }
                Ok(inst)
            }
            Err(e) => Err(PdfError::PdfiumUnavailable(format!(
                "Gagal inisialisasi PDFium statis bawaan (sudah tertaut di executable, tanpa pdfium.dll): {e:?}"
            ))),
        }
    }

    #[cfg(not(windows))]
    {
        let mut errors: Vec<String> = Vec::new();
        let candidates = candidate_library_paths();
        for path in &candidates {
            if !path.is_file() {
                continue;
            }
            match Pdfium::bind_to_library(path) {
                Ok(bindings) => {
                    let inst = Arc::new(Pdfium::new(bindings));
                    let _ = GLOBAL_PDFIUM.set(Arc::clone(&inst));
                    return Ok(Arc::clone(GLOBAL_PDFIUM.get().unwrap_or(&inst)));
                }
                Err(e) => {
                    errors.push(format!("{}: {e:?}", path.display()));
                }
            }
        }

        // Fallback terakhir: pencarian dynamic loader sistem (`libpdfium.so` via LD_LIBRARY_PATH atau PATH).
        match Pdfium::bind_to_system_library() {
            Ok(bindings) => {
                let inst = Arc::new(Pdfium::new(bindings));
                let _ = GLOBAL_PDFIUM.set(Arc::clone(&inst));
                if let Some(inst_ref) = GLOBAL_PDFIUM.get() {
                    return Ok(Arc::clone(inst_ref));
                }
                Ok(inst)
            }
            Err(e) => {
                errors.push(format!("system default loader: {e:?}"));
                Err(PdfError::PdfiumUnavailable(format!(
                    "Tidak menemukan libpdfium.so di samping executable atau loader sistem. Rincian: {}",
                    errors.join(" | ")
                )))
            }
        }
    }
}

pub(crate) fn extract_via_default_runtime(bytes: &[u8]) -> Result<RawPdfiumData, PdfError> {
    let p = global_pdfium()?;
    extract_raw_with_instance(&p, bytes)
}

/// Ekstraksi penuh halaman 1–2 dengan instance `Pdfium` eksplisit (dipakai test yang memiliki `pdfium.dll` path).
pub fn extract_with_pdfium(pdfium: &Pdfium, bytes: &[u8]) -> Result<RawPdfiumData, PdfError> {
    extract_raw_with_instance(pdfium, bytes)
}

pub(crate) fn extract_raw_with_instance(
    pdfium: &Pdfium,
    bytes: &[u8],
) -> Result<RawPdfiumData, PdfError> {
    if bytes.len() < 5 || &bytes[..5] != b"%PDF-" {
        return Err(PdfError::InvalidPdfHeader {
            path: "<bytes>".to_string(),
        });
    }
    let doc = pdfium
        .load_pdf_from_byte_vec(bytes.to_vec(), None)
        .map_err(|e| PdfError::PdfiumOperation(format!("load PDF: {e:?}")))?;

    let page_count: u32 = doc.pages().len().max(0) as u32;
    let meta = doc.metadata();
    let get_tag = |t: PdfDocumentMetadataTagType| -> Option<String> {
        meta.get(t)
            .map(|m| m.value().trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let info_title = get_tag(PdfDocumentMetadataTagType::Title);
    let info_author = get_tag(PdfDocumentMetadataTagType::Author);
    let info_subject = get_tag(PdfDocumentMetadataTagType::Subject);
    let info_keywords = get_tag(PdfDocumentMetadataTagType::Keywords);

    let mut text_page_1 = String::new();
    let mut text_page_2 = String::new();
    let mut link_urls: Vec<String> = Vec::new();

    for idx in 0..2 {
        let Some(p) = doc.pages().get(idx).ok() else {
            continue;
        };
        let t = p.text().map(|txt| txt.all()).unwrap_or_default();
        if idx == 0 {
            text_page_1 = t;
        } else {
            text_page_2 = t;
        }

        for link in p.links().iter() {
            if let Some(action) = link.action() {
                if let Some(uri_action) = action.as_uri_action() {
                    if let Ok(uri) = uri_action.uri() {
                        if !uri.trim().is_empty() && !link_urls.contains(&uri) {
                            link_urls.push(uri);
                        }
                    }
                }
            }
        }
        for annot in p.annotations().iter() {
            if let Some(link_ann) = annot.as_link_annotation() {
                if let Ok(link) = link_ann.link() {
                    if let Some(action) = link.action() {
                        if let Some(uri_action) = action.as_uri_action() {
                            if let Ok(uri) = uri_action.uri() {
                                if !uri.trim().is_empty() && !link_urls.contains(&uri) {
                                    link_urls.push(uri);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(RawPdfiumData {
        page_count,
        info_title,
        info_author,
        info_subject,
        info_keywords,
        text_page_1,
        text_page_2,
        link_urls,
    })
}

/// Merender halaman `page_indexes` (indeks mulai 0, mis. `[0, 1]` untuk halaman 1 dan halaman 2)
/// ke bitmap RGBA dengan lebar target maksimal `max_width_px` (skala proporsional dari `PdfPoints`).
pub fn render_pages_from_bytes(
    bytes: &[u8],
    page_indexes: &[u32],
    max_width_px: i32,
) -> Result<Vec<RenderedBitmap>, PdfError> {
    if bytes.len() < 5 || &bytes[..5] != b"%PDF-" {
        return Err(PdfError::InvalidPdfHeader {
            path: "<bytes>".to_string(),
        });
    }
    let p = global_pdfium()?;
    render_pages_with_instance(&p, bytes, page_indexes, max_width_px)
}

pub fn render_pages_with_instance(
    pdfium: &Pdfium,
    bytes: &[u8],
    page_indexes: &[u32],
    max_width_px: i32,
) -> Result<Vec<RenderedBitmap>, PdfError> {
    let doc = pdfium
        .load_pdf_from_byte_vec(bytes.to_vec(), None)
        .map_err(|e| PdfError::PdfiumOperation(format!("load PDF render: {e:?}")))?;
    let total_pages = doc.pages().len().max(0) as u32;
    let target_w = max_width_px.clamp(40, 4096);
    let mut out = Vec::new();
    for &idx in page_indexes {
        if idx >= total_pages {
            continue;
        }
        let page = doc
            .pages()
            .get(idx as i32)
            .map_err(|e| PdfError::PdfiumOperation(format!("halaman {idx}: {e:?}")))?;
        let w_pts = page.width().value.max(1.0);
        let h_pts = page.height().value.max(1.0);
        let ratio = h_pts / w_pts;
        let target_h = ((target_w as f32) * ratio).round().max(40.0) as i32;
        let rot = page.rotation().ok();
        let bmp = page
            .render(target_w, target_h, rot)
            .map_err(|e| PdfError::PdfiumOperation(format!("render halaman {idx}: {e:?}")))?;
        out.push(RenderedBitmap {
            width: bmp.width().max(0) as u32,
            height: bmp.height().max(0) as u32,
            rgba: bmp.as_rgba_bytes(),
            page_index: idx,
        });
    }
    Ok(out)
}

pub fn render_thumbnail_from_path(
    path: &Path,
    page_index: u32,
    max_width_px: i32,
) -> Result<RenderedBitmap, PdfError> {
    let bytes = std::fs::read(path).map_err(|e| PdfError::ReadFailed {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    let sha = sha256_hex(&bytes);
    let mut pages = render_pages_from_bytes(&bytes, &[page_index], max_width_px)?;
    let out = pages.pop().ok_or_else(|| {
        PdfError::PdfiumOperation(format!(
            "PDF ({}) tidak memiliki halaman indeks {} atau gagal render",
            &sha[..sha.len().min(8)],
            page_index + 1
        ))
    })?;
    Ok(out)
}

/// Mencocokkan frasa `query` (tidak peka huruf besar/kecil, spasi/bar-baris dinormalisasi) ke daftar
/// teks per halaman (`texts[0]` = halaman 1). Mengembalikan nomor halaman 1-based terurut.
pub(crate) fn matching_pages_from_texts(texts: &[String], query: &str) -> Vec<u32> {
    let needle = query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut pages = Vec::new();
    for (idx, txt) in texts.iter().enumerate() {
        let norm = txt
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if norm.contains(&needle) {
            let page_no = u32::try_from(idx + 1).unwrap_or(u32::MAX);
            pages.push(page_no);
        }
    }
    pages
}

/// Mencari kata/frasa di seluruh halaman PDF memakai runtime PDFium global (luring, tanpa jaringan).
/// Hasilnya adalah nomor halaman 1-based yang dapat langsung dipakai tombol loncat di PDF Reader.
pub fn search_text_in_pdf_bytes(bytes: &[u8], query: &str) -> Result<Vec<u32>, PdfError> {
    let p = global_pdfium()?;
    search_text_with_pdfium(&p, bytes, query)
}

/// Versi `search_text_in_pdf_bytes` dengan instance `Pdfium` eksplisit (dipakai test dan pemanggil terkontrol).
pub fn search_text_with_pdfium(
    pdfium: &Pdfium,
    bytes: &[u8],
    query: &str,
) -> Result<Vec<u32>, PdfError> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    if bytes.len() < 5 || &bytes[..5] != b"%PDF-" {
        return Err(PdfError::InvalidPdfHeader {
            path: "<bytes>".to_string(),
        });
    }
    let doc = pdfium
        .load_pdf_from_byte_vec(bytes.to_vec(), None)
        .map_err(|e| PdfError::PdfiumOperation(format!("load PDF untuk pencarian teks: {e:?}")))?;
    let page_count: u32 = doc.pages().len().max(0) as u32;
    let mut texts: Vec<String> = Vec::with_capacity(page_count as usize);
    for idx in 0..page_count {
        let t = match doc.pages().get(idx as i32) {
            Ok(p) => p.text().map(|txt| txt.all()).unwrap_or_default(),
            Err(_) => String::new(),
        };
        texts.push(t);
    }
    Ok(matching_pages_from_texts(&texts, query))
}
