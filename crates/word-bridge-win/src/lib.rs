//! `sitasirs-word-bridge-win` — Jembatan COM ke Microsoft Word Desktop (`§5.6` & `§8`).
//!
//! - Seluruh objek COM (`IDispatch`) dibuat, dipakai, dan dilepas **hanya pada satu worker thread STA
//!   (`COINIT_APARTMENTTHREADED`)** yang hidup di satu thread terdedikasi. Thread UI lain (mis. `egui`)
//!   berkomunikasi lewat channel pesan sehingga objek COM tidak pernah dipindahkan lintas thread.
//! - Pemilihan kode field menggunakan `wdFieldAddin = 81` (`ADDIN CSL_CITATION ...` / `ADDIN CSL_BIBLIOGRAPHY ...`).
//! - Semua mutasi sitasi & daftar pustaka dibungkus `UndoRecord.StartCustomRecord` / `EndCustomRecord` lewat
//!   `UndoRecordGuard` sehingga satu tekanan `Ctrl+Z` di Word membatalkan seluruh aksi.
//! - Hotkey global (`Alt+M` default, opsional `Alt+Shift+M`/`Ctrl+Shift+M`/`F9`) **hanya memicu Quick Picker**
//!   saat `GetForegroundWindow()` memang milik proses `WINWORD.EXE` (`WH_KEYBOARD_LL` hook kontekstual).
//!   Di luar Word, tombol diteruskan 100% normal ke aplikasi tersebut lewat `CallNextHookEx`.
//! - Di non-Windows crate ini tetap bisa dikompilasi (API lintas OS identik) dengan method jembatan langsung
//!   mengembalikan `WordPortError::UnsupportedPlatform`, sedangkan logika murni (presets hotkey, kebijakan backoff
//!   `RPC_E_CALL_REJECTED`, keputusan elevasi UIPI) diuji di semua OS.

#[cfg(windows)]
mod hotkey;
#[cfg(windows)]
mod win_com;

use std::time::Duration;

use sitasirs_core_model::HotkeyPreset;
use sitasirs_csl_engine::{ParagraphFormatSpec, RichSpan};
use sitasirs_word_protocol::{FieldInsertionSpec, WordDocumentPort, WordFieldInfo, WordPortError};

/// Satu kombinasi tombol untuk hotkey global (representasi murni, bebas dependensi Windows supaya dapat diuji lintas OS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyBinding {
    pub alt: bool,
    pub control: bool,
    pub shift: bool,
    pub key_char: char,
    pub f_number: u8,
}

impl HotkeyBinding {
    pub fn label(&self) -> String {
        let mut s = String::new();
        if self.control {
            s.push_str("Ctrl+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        if self.f_number > 0 {
            s.push_str(&format!("F{}", self.f_number));
        } else {
            s.extend(self.key_char.to_uppercase());
        }
        s
    }

    pub fn is_alt_m(&self) -> bool {
        self.alt && !self.control && !self.shift && self.key_char.eq_ignore_ascii_case(&'M')
    }
}

/// Ubah `HotkeyPreset` (dari `AppConfig.word_hotkey`) menjadi `HotkeyBinding` konkret.
pub fn binding_for_preset(preset: HotkeyPreset) -> HotkeyBinding {
    match preset {
        HotkeyPreset::AltM => HotkeyBinding {
            alt: true,
            control: false,
            shift: false,
            key_char: 'M',
            f_number: 0,
        },
        HotkeyPreset::AltShiftM => HotkeyBinding {
            alt: true,
            control: false,
            shift: true,
            key_char: 'M',
            f_number: 0,
        },
        HotkeyPreset::CtrlShiftM => HotkeyBinding {
            alt: false,
            control: true,
            shift: true,
            key_char: 'M',
            f_number: 0,
        },
        HotkeyPreset::F9 => HotkeyBinding {
            alt: false,
            control: false,
            shift: false,
            key_char: 'F',
            f_number: 9,
        },
    }
}

/// Keputusan kontekstual hotkey (`§5.6.2` & `§8.7`): hotkey global hanya aktif bila jendela foreground adalah Word.
pub fn should_trigger_word_hotkey(is_foreground_winword: bool, _preset: HotkeyPreset) -> bool {
    is_foreground_winword
}

/// Hasil keputusan UIPI (User Interface Privilege Isolation) untuk pesan yang jelas kepada pengguna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevationGuidance {
    None,
    AdviseRunSitasirsAsAdmin,
    AdviseRunSitasirsWithoutAdmin,
}

pub fn elevation_guidance(word_elevated: bool, sitasirs_elevated: bool) -> ElevationGuidance {
    match (word_elevated, sitasirs_elevated) {
        (true, false) => ElevationGuidance::AdviseRunSitasirsAsAdmin,
        (false, true) => ElevationGuidance::AdviseRunSitasirsWithoutAdmin,
        _ => ElevationGuidance::None,
    }
}

pub fn message_for_guidance(g: &ElevationGuidance) -> Option<String> {
    match g {
        ElevationGuidance::None => None,
        ElevationGuidance::AdviseRunSitasirsAsAdmin => Some(
            "Microsoft Word berjalan sebagai Administrator, sedangkan SitasiRS tidak. Windows (UIPI) memblokir integrasi. \
             Tutup SitasiRS, lalu jalankan SitasiRS.exe dengan klik kanan → \"Run as administrator\" — atau jalankan Word tanpa Administrator."
                .to_string(),
        ),
        ElevationGuidance::AdviseRunSitasirsWithoutAdmin => Some(
            "SitasiRS berjalan sebagai Administrator sedangkan Microsoft Word tidak (atau sebaliknya). \
             Samakan tingkat izin kedua aplikasi (disarankan keduanya tanpa Administrator)."
                .to_string(),
        ),
    }
}

/// Mengecek apakah kode HRESULT merupakan penolakan panggilan karena Word sedang sibuk (`RPC_E_CALL_REJECTED`
/// `0x80010001`, `RPC_E_SERVERCALL_RETRYLATER` `0x8001010A`, `RPC_E_SERVERCALL_REJECTED` `0x8001010B`).
pub fn is_retryable_busy_hresult_code(code_u32: u32) -> bool {
    matches!(code_u32, 0x8001_0001 | 0x8001_010A | 0x8001_010B)
}

/// Kebijakan *retry* terbatas dengan backoff linear halus — tidak pernah mengulang tanpa batas (`§8.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            base_delay_ms: 150,
            max_delay_ms: 1_500,
        }
    }
}

impl RetryPolicy {
    /// Kebijakan **tanpa pengulangan** untuk operasi yang tidak idempoten (mutasi dokumen).
    ///
    /// Mengulang mutasi setelah `RPC_E_CALL_REJECTED` dapat menyisipkan sitasi dua kali; Word hanya
    /// menolak panggilan *sebelum* pekerjaan dimulai pada sebagian kasus, sehingga titik pasti
    /// "belum terjadi apa-apa" tidak dapat dijamin (audit A-P0-06).
    pub fn once() -> Self {
        Self {
            max_attempts: 1,
            base_delay_ms: 0,
            max_delay_ms: 0,
        }
    }

    pub fn delay_for_attempt(&self, attempt_index_zero_based: u32) -> Duration {
        let raw = self
            .base_delay_ms
            .saturating_mul(u64::from(attempt_index_zero_based) + 1);
        Duration::from_millis(raw.min(self.max_delay_ms.max(self.base_delay_ms)))
    }
}

/// Menjalankan `op` dengan pengulangan terbatas hanya saat mengembalikan `WordPortError::BusyOrRejected`.
pub fn run_with_retry<T, F>(policy: RetryPolicy, mut op: F) -> Result<T, WordPortError>
where
    F: FnMut() -> Result<T, WordPortError>,
{
    let total = policy.max_attempts.max(1);
    let mut attempt = 0_u32;
    loop {
        match op() {
            Ok(v) => return Ok(v),
            Err(WordPortError::BusyOrRejected(msg)) if attempt + 1 < total => {
                let delay = policy.delay_for_attempt(attempt);
                if !delay.is_zero() {
                    std::thread::sleep(delay);
                }
                attempt += 1;
                let _ = msg;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Jembatan ke Microsoft Word (`WordDocumentPort` lintas OS).
/// Di Windows meneruskan panggilan ke `ComWordBridge` di worker STA; di non-Windows memberi error informatif.
pub struct WordBridge {
    #[cfg(windows)]
    inner: win_com::StaBridgeHandle,
}

impl WordBridge {
    /// Membuat jembatan (di Windows menjalankan worker STA latar belakang; belum harus terhubung ke Word).
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            inner: win_com::StaBridgeHandle::spawn(),
        }
    }

    /// Cek apakah jendela yang sedang di depan adalah Microsoft Word (`WINWORD.EXE`) — cepat, tanpa COM Invoke.
    pub fn is_winword_process_foreground(&self) -> bool {
        self.is_word_foreground()
    }

    pub fn status_label(&self) -> String {
        #[cfg(windows)]
        {
            if self.is_winword_process_foreground() {
                "Word Siap (WINWORD.EXE di depan)".to_string()
            } else {
                "Word Belum di Depan".to_string()
            }
        }
        #[cfg(not(windows))]
        {
            "Integrasi Word Langsung Khusus Windows (tersedia Export .docx / MockDocument)"
                .to_string()
        }
    }
}

impl Default for WordBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl WordDocumentPort for WordBridge {
    fn document_name(&self) -> String {
        #[cfg(windows)]
        {
            self.inner
                .run_sync(|s| Ok(s.document_name()))
                .unwrap_or_else(|_| "Dokumen Word (tidak terhubung)".to_string())
        }
        #[cfg(not(windows))]
        {
            "N/A (Integrasi Word hanya di Windows)".to_string()
        }
    }

    fn is_word_foreground(&self) -> bool {
        #[cfg(windows)]
        {
            self.inner.is_winword_foreground_now()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    fn start_undo_record(&mut self, name: &str) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let n = name.to_string();
            self.inner.run_sync_once(move |s| s.start_undo_record(&n))
        }
        #[cfg(not(windows))]
        {
            let _ = name;
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn end_undo_record(&mut self) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            self.inner.run_sync_once(|s| s.end_undo_record())
        }
        #[cfg(not(windows))]
        {
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn insert_text_at_selection(&mut self, text: &str) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let t = text.to_string();
            self.inner
                .run_sync_once(move |s| s.insert_text_at_selection(&t))
        }
        #[cfg(not(windows))]
        {
            let _ = text;
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn insert_field(&mut self, spec: &FieldInsertionSpec) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let spec_c = spec.clone();
            self.inner.run_sync_once(move |s| s.insert_field(&spec_c))
        }
        #[cfg(not(windows))]
        {
            let _ = spec;
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn list_fields(&self) -> Result<Vec<WordFieldInfo>, WordPortError> {
        #[cfg(windows)]
        {
            self.inner.run_sync(|s| s.list_fields())
        }
        #[cfg(not(windows))]
        {
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn update_field(
        &mut self,
        index: usize,
        new_code: &str,
        new_spans: &[RichSpan],
    ) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let code = new_code.to_string();
            let spans = new_spans.to_vec();
            self.inner
                .run_sync_once(move |s| s.update_field(index, &code, &spans))
        }
        #[cfg(not(windows))]
        {
            let _ = (index, new_code, new_spans);
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn unlink_field(&mut self, index: usize) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            self.inner.run_sync_once(move |s| s.unlink_field(index))
        }
        #[cfg(not(windows))]
        {
            let _ = index;
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn set_bibliography_paragraphs(
        &mut self,
        code: &str,
        paragraphs: &[Vec<RichSpan>],
        paragraph_format: &ParagraphFormatSpec,
    ) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let c = code.to_string();
            let p = paragraphs.to_vec();
            let fmt = *paragraph_format;
            self.inner
                .run_sync_once(move |s| s.set_bibliography_paragraphs(&c, &p, &fmt))
        }
        #[cfg(not(windows))]
        {
            let _ = (code, paragraphs, paragraph_format);
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn bibliography_texts(&self) -> Result<Vec<String>, WordPortError> {
        #[cfg(windows)]
        {
            self.inner.run_sync(|s| s.bibliography_texts())
        }
        #[cfg(not(windows))]
        {
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn unlink_all_addin_fields(&mut self) -> Result<usize, WordPortError> {
        #[cfg(windows)]
        {
            self.inner.run_sync_once(|s| s.unlink_all_addin_fields())
        }
        #[cfg(not(windows))]
        {
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn save_snapshot_docx(&self, dest_path: &std::path::Path) -> Result<(), WordPortError> {
        #[cfg(windows)]
        {
            let p = dest_path.to_path_buf();
            self.inner.run_sync_once(move |s| s.save_snapshot_docx(&p))
        }
        #[cfg(not(windows))]
        {
            let _ = dest_path;
            Err(WordPortError::UnsupportedPlatform)
        }
    }

    fn export_clean_docx_to(&self, dest_path: &std::path::Path) -> Result<usize, WordPortError> {
        #[cfg(windows)]
        {
            let p = dest_path.to_path_buf();
            self.inner
                .run_sync_once(move |s| s.export_clean_docx_to(&p))
        }
        #[cfg(not(windows))]
        {
            let _ = dest_path;
            Err(WordPortError::UnsupportedPlatform)
        }
    }
}

/// Pintasan global kontekstual khusus `WINWORD.EXE`.
/// Di Windows memakai hook keyboard tingkat rendah `WH_KEYBOARD_LL` pada thread listener dengan message loop
/// Win32 (`GetMessageW` tanpa polling CPU berlebih): tombol hanya diblokir dari Word bila `WINWORD.EXE` sedang
/// di depan, dan di luar Word diteruskan normal ke aplikasi lain. `Drop` selalu melepas hook dan menghentikan thread.
/// Di non-Windows menjadi no-op yang aman.
pub struct ContextualHotkey {
    #[cfg(windows)]
    inner: hotkey::HotkeyThread,
}

impl ContextualHotkey {
    pub fn start<F>(preset: HotkeyPreset, on_hotkey: F) -> Result<Self, String>
    where
        F: Fn() + Send + Sync + 'static,
    {
        #[cfg(windows)]
        {
            hotkey::HotkeyThread::start(binding_for_preset(preset), std::sync::Arc::new(on_hotkey))
                .map(|inner| Self { inner })
        }
        #[cfg(not(windows))]
        {
            let _ = (preset, on_hotkey);
            Err("Hotkey global Word hanya tersedia di Windows.".to_string())
        }
    }

    pub fn update_preset(&mut self, preset: HotkeyPreset) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.inner.re_register(binding_for_preset(preset))
        }
        #[cfg(not(windows))]
        {
            let _ = preset;
            Err("Hotkey global Word hanya tersedia di Windows.".to_string())
        }
    }
}

/// Helper lintas OS memeriksa apakah nama path exe Windows merujuk ke `WINWORD.EXE` (case-insensitive).
pub fn is_winword_executable_name(full_image_path: &str) -> bool {
    let norm = full_image_path.trim().replace('/', "\\");
    let last = norm.rsplit('\\').next().unwrap_or(norm.as_str());
    last.eq_ignore_ascii_case("WINWORD.EXE")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sitasirs_csl_engine::CslEngine;
    use sitasirs_word_protocol::MockDocument;

    #[test]
    fn hotkey_presets_and_winword_context_guard() {
        assert!(binding_for_preset(HotkeyPreset::AltM).is_alt_m());
        assert!(binding_for_preset(HotkeyPreset::AltM).alt);
        assert_eq!(
            binding_for_preset(HotkeyPreset::AltShiftM).label(),
            "Alt+Shift+M"
        );
        assert_eq!(
            binding_for_preset(HotkeyPreset::CtrlShiftM).label(),
            "Ctrl+Shift+M"
        );
        assert_eq!(binding_for_preset(HotkeyPreset::F9).label(), "F9");
        assert!(!binding_for_preset(HotkeyPreset::AltShiftM).is_alt_m());

        // Tidak pernah memicu ke aplikasi selain Word (`§8.7`).
        assert!(should_trigger_word_hotkey(true, HotkeyPreset::AltM));
        assert!(!should_trigger_word_hotkey(false, HotkeyPreset::AltM));
        assert!(!should_trigger_word_hotkey(false, HotkeyPreset::F9));

        assert!(is_winword_executable_name(
            "C:\\Program Files\\Microsoft Office\\root\\Office16\\WINWORD.EXE"
        ));
        assert!(is_winword_executable_name("C:/Office16/winword.exe"));
        assert!(!is_winword_executable_name(
            "C:\\Windows\\System32\\notepad.exe"
        ));
        assert!(!is_winword_executable_name("C:\\Tools\\mywinword2.exe"));
        assert!(!is_winword_executable_name(""));
    }

    #[test]
    fn backoff_and_uipi_rules_are_sane() {
        assert!(is_retryable_busy_hresult_code(0x8001_0001));
        assert!(is_retryable_busy_hresult_code(0x8001_010A));
        assert!(is_retryable_busy_hresult_code(0x8001_010B));
        assert!(!is_retryable_busy_hresult_code(0x8004_0171));
        assert!(!is_retryable_busy_hresult_code(0x8000_7005)); // E_ACCESSDENIED tidak diulang

        let p = RetryPolicy::default();
        assert!(p.delay_for_attempt(0) < p.delay_for_attempt(3));
        assert!(p.delay_for_attempt(100) <= Duration::from_millis(p.max_delay_ms));

        let fast = RetryPolicy {
            max_attempts: 3,
            base_delay_ms: 0,
            max_delay_ms: 0,
        };
        let mut calls = 0_u32;
        let ok_after_retry = run_with_retry(fast, || {
            calls += 1;
            if calls < 3 {
                Err(WordPortError::BusyOrRejected("sibuk".to_string()))
            } else {
                Ok(42_i32)
            }
        });
        assert_eq!(ok_after_retry.ok(), Some(42));
        assert_eq!(calls, 3);

        let mut fatal_calls = 0_u32;
        let fatal = run_with_retry(fast, || -> Result<(), WordPortError> {
            fatal_calls += 1;
            Err(WordPortError::NotRunning("tidak aktif".to_string()))
        });
        assert!(matches!(fatal, Err(WordPortError::NotRunning(_))));
        assert_eq!(fatal_calls, 1);

        assert_eq!(
            elevation_guidance(true, false),
            ElevationGuidance::AdviseRunSitasirsAsAdmin
        );
        assert_eq!(
            elevation_guidance(false, true),
            ElevationGuidance::AdviseRunSitasirsWithoutAdmin
        );
        assert_eq!(elevation_guidance(false, false), ElevationGuidance::None);
        assert_eq!(elevation_guidance(true, true), ElevationGuidance::None);
        assert!(message_for_guidance(&elevation_guidance(true, false)).is_some());
        assert!(message_for_guidance(&elevation_guidance(true, true)).is_none());
    }

    #[test]
    fn operasi_mutasi_tidak_diulang_saat_word_sibuk() {
        // `RetryPolicy::once()` dipakai semua mutasi dokumen (sisip/ubah/unlink/simpan):
        // satu kegagalan "sibuk" harus langsung dilaporkan, bukan diulang (audit A-P0-06).
        let mut panggilan = 0_u32;
        let hasil: Result<(), WordPortError> = run_with_retry(RetryPolicy::once(), || {
            panggilan += 1;
            Err(WordPortError::BusyOrRejected("sibuk".to_string()))
        });
        assert!(matches!(hasil, Err(WordPortError::BusyOrRejected(_))));
        assert_eq!(panggilan, 1, "mutasi tidak boleh diulang otomatis");
    }

    #[test]
    fn word_document_port_contract_works_via_mock_document_port() {
        // Buktikan kontrak WordDocumentPort yang sama dapat dipakai `word-protocol` workflow tanpa Word asli.
        let ref_item = sitasirs_core_model::Reference {
            title: "Analisis Penggunaan Sistem Informasi Akademik".to_string(),
            year: Some(2024),
            container_title: "Jurnal Teknologi Informasi".to_string(),
            ..sitasirs_core_model::Reference::default()
        };
        let engine = CslEngine::load("apa", None, "id-ID").expect("apa engine");
        let mut doc = MockDocument::new("Tes.docx", &["Paragraf awal."]);
        let inputs = vec![sitasirs_csl_engine::CitationInput::new(&ref_item)];
        sitasirs_word_protocol::insert_citation_and_refresh(&mut doc, &engine, &inputs)
            .expect("insert via port");
        assert!(!doc.bibliography_texts().unwrap_or_default().is_empty());

        let bridge = WordBridge::new();
        assert!(!bridge.status_label().is_empty());
        #[cfg(not(windows))]
        {
            let mut bridge = bridge;
            assert!(!bridge.is_word_foreground());
            assert!(matches!(
                bridge.start_undo_record("uji"),
                Err(WordPortError::UnsupportedPlatform)
            ));
            assert!(bridge.list_fields().is_err());
        }
    }
}
