//! `config.toml` — seluruh pengaturan pengguna (email polite pool, API key opsional, hotkey, tema, template nama PDF).
//! Berkas ini disimpan di `<root_data>/config.toml` dan tidak pernah ter-commit ke Git (sudah di `.gitignore`).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::atomic::atomic_write_text;
use crate::item::string_enum;

string_enum! {
    /// Tema warna antarmuka (Light default, Dark arang netral, Sepia kertas hangat).
    pub enum Theme {
        Light = "light",
        Dark = "dark",
        Sepia = "sepia"
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::Light
    }
}

string_enum! {
    /// Bahasa antarmuka (`Indonesia` / `English`) — hanya satu tabel bahasa yang dimuat di memori.
    pub enum UiLanguage {
        Indonesian = "id",
        English = "en"
    }
}

impl UiLanguage {
    /// Nama bahasa yang ditampilkan di Pengaturan sesuai `MASTER_PROMPT.md` (`Indonesia`/`English`).
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Indonesian => "Indonesia",
            Self::English => "English",
        }
    }
}

impl Default for UiLanguage {
    fn default() -> Self {
        Self::Indonesian
    }
}

string_enum! {
    /// Preset pintasan keyboard pemanggil Quick Citation Picker di Microsoft Word.
    pub enum HotkeyPreset {
        AltM = "alt+m",
        AltShiftM = "alt+shift+m",
        CtrlShiftM = "ctrl+shift+m",
        F9 = "f9"
    }
}

impl HotkeyPreset {
    /// Label teks cantik untuk badge dan UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::AltM => "Alt+M",
            Self::AltShiftM => "Alt+Shift+M",
            Self::CtrlShiftM => "Ctrl+Shift+M",
            Self::F9 => "F9",
        }
    }
}

impl Default for HotkeyPreset {
    fn default() -> Self {
        Self::AltM
    }
}

fn default_rename_template() -> String {
    "{year}_{first_author}_{short_title}".to_string()
}
fn default_max_pdf_download_mb() -> u32 {
    100
}
fn default_max_http_response_mb() -> u32 {
    20
}
fn default_http_timeout_seconds() -> u64 {
    20
}
fn default_csl_style() -> String {
    "apa".to_string()
}
fn default_csl_locale() -> String {
    "id-ID".to_string()
}
fn default_true() -> bool {
    true
}

/// Seluruh konfigurasi aplikasi SitasiRS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Email polite pool opsional dari Pengaturan (kosong = tidak dikirim ke server eksternal).
    pub polite_pool_email: String,
    /// API key opsional OpenAlex dari Pengaturan (kosong = tanpa API key).
    ///
    /// Ditulis ke `config.toml` dalam bentuk terenkripsi DPAPI (`dpapi:<hex>`) di Windows; bentuk
    /// lama tanpa awalan tetap terbaca (lihat `secret`).
    #[serde(
        default,
        serialize_with = "crate::secret::serialize_field",
        deserialize_with = "crate::secret::deserialize_field"
    )]
    pub openalex_api_key: String,
    /// API key opsional Semantic Scholar dari Pengaturan (perlakuan sama dengan `openalex_api_key`).
    #[serde(
        default,
        serialize_with = "crate::secret::serialize_field",
        deserialize_with = "crate::secret::deserialize_field"
    )]
    pub semantic_scholar_api_key: String,
    /// Tema aktif (Light default).
    pub theme: Theme,
    /// Bahasa UI (`id` atau `en`).
    pub language: UiLanguage,
    /// Bila `false` (default) PDF disimpan datar di `pdfs/`; bila `true` di `pdfs/{year}/`.
    pub pdf_subfolder_by_year: bool,
    /// Template penamaan file PDF tanpa ekstensi (bisa berisi token `{year}`, `{first_author}`, dll.).
    #[serde(default = "default_rename_template")]
    pub pdf_rename_template: String,
    /// Apakah nama file PDF otomatis diganti ketika metadata berubah.
    pub auto_rename_pdf: bool,
    /// Batas ukuran maksimum unduh PDF dalam MB (default 100 MB).
    #[serde(default = "default_max_pdf_download_mb")]
    pub max_pdf_download_mb: u32,
    /// Batas ukuran maksimum respons HTTP JSON/XML/HTML dalam MB.
    #[serde(default = "default_max_http_response_mb")]
    pub max_http_response_mb: u32,
    /// Timeout permintaan HTTP dalam detik.
    #[serde(default = "default_http_timeout_seconds")]
    pub http_timeout_seconds: u64,
    /// ID gaya CSL aktif (`apa`, `ieee`, `nlm-citation-sequence-brackets`, dll. atau nama file `.csl` kustom).
    #[serde(default = "default_csl_style")]
    pub csl_style_id: String,
    /// Locale CSL aktif (`id-ID` atau `en-US`).
    #[serde(default = "default_csl_locale")]
    pub csl_locale: String,
    /// Menampilkan DOI sebagai tautan `https://doi.org/...` pada daftar pustaka.
    #[serde(default = "default_true")]
    pub doi_as_url: bool,
    /// Preset hotkey Word (`Alt+M` default).
    pub word_hotkey: HotkeyPreset,
    /// Mini Floating Word Toolbar (nonaktif secara default).
    pub mini_floating_toolbar: bool,
    /// Auto-start bersama Windows — **selalu default OFF**, hanya ditulis Registry atas klik eksplisit pengguna.
    pub auto_start_with_windows: bool,
    /// Auto-sync ekspor `references.bib` ke `exports/` setiap kali data berubah.
    pub auto_sync_bib: bool,
    /// Auto-sync ekspor `references.yml` (Hayagriva) ke `exports/` setiap kali data berubah.
    pub auto_sync_yml: bool,
    /// Baris tabel compact (`26 px`) vs nyaman (`28 px`).
    pub compact_rows: bool,
    /// Minimalkan ke system tray saat tombol tutup ditekan (agar hotkey Word tetap aktif dan hemat CPU).
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    /// Bila `false` (default) daftar referensi memakai tampilan Kartu Editorial; bila `true` memakai Tabel Kompak.
    #[serde(default)]
    pub compact_table_view: bool,
    /// Status tampil panel navigasi kiri (default `true`).
    #[serde(default = "default_true")]
    pub show_left_panel: bool,
    /// Status tampil panel detail kanan (default `true`).
    #[serde(default = "default_true")]
    pub show_right_panel: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            polite_pool_email: String::new(),
            openalex_api_key: String::new(),
            semantic_scholar_api_key: String::new(),
            theme: Theme::Light,
            language: UiLanguage::Indonesian,
            pdf_subfolder_by_year: false,
            pdf_rename_template: default_rename_template(),
            auto_rename_pdf: false,
            max_pdf_download_mb: default_max_pdf_download_mb(),
            max_http_response_mb: default_max_http_response_mb(),
            http_timeout_seconds: default_http_timeout_seconds(),
            csl_style_id: default_csl_style(),
            csl_locale: default_csl_locale(),
            doi_as_url: true,
            word_hotkey: HotkeyPreset::default(),
            mini_floating_toolbar: false,
            auto_start_with_windows: false,
            auto_sync_bib: false,
            auto_sync_yml: false,
            compact_rows: false,
            minimize_to_tray: true,
            compact_table_view: false,
            show_left_panel: true,
            show_right_panel: true,
        }
    }
}

impl AppConfig {
    /// Ringkasan config aman untuk log (`api_key` tidak pernah ditulis, email diringkas sebagai status).
    pub fn safe_log_summary(&self) -> String {
        format!(
            "theme={} lang={} style={} locale={} hotkey={} email_pool_terisi={} openalex_key_terisi={} s2_key_terisi={} portable_hotkeys_ok={}",
            self.theme.as_str(),
            self.language.as_str(),
            self.csl_style_id,
            self.csl_locale,
            self.word_hotkey.as_str(),
            !self.polite_pool_email.trim().is_empty(),
            !self.openalex_api_key.trim().is_empty(),
            !self.semantic_scholar_api_key.trim().is_empty(),
            !self.mini_floating_toolbar
        )
    }
}

/// Memuat `config.toml` dari `data_root` tanpa pernah panic.
/// Mengembalikan `(config, warning_opsional)` — bila isi berkas rusak, aplikasi tetap berjalan dengan nilai bawaan dan pesan peringatan jujur.
pub fn load_config(data_root: &Path) -> (AppConfig, Option<String>) {
    let path = data_root.join("config.toml");
    match fs::read_to_string(&path) {
        Ok(text) => match toml::from_str::<AppConfig>(&text) {
            Ok(cfg) => {
                // `A-P1-04`: berkas lama menyimpan API key sebagai teks biasa. Bila DPAPI tersedia,
                // tulis ulang sekali di sini sehingga kunci terenkripsi tanpa menunggu pengguna
                // membuka Pengaturan. Kegagalan tulis diabaikan (mode baca-saja tetap berjalan).
                if crate::secret::proteksi_tersedia() && crate::secret::ada_kunci_plaintext(&text) {
                    let _ = save_config(data_root, &cfg);
                }
                (cfg, None)
            }
            Err(err) => {
                let msg = format!(
                    "Berkas config.toml memiliki format tidak sah ({err}). Pengaturan sementara dikembalikan ke nilai awal yang aman; perbaiki atau hapus {} bila ingin mengulang.",
                    path.display()
                );
                (AppConfig::default(), Some(msg))
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => (AppConfig::default(), None),
        Err(err) => {
            let msg = format!(
                "config.toml tidak dapat dibaca ({err}). Pengaturan bawaan digunakan sementara."
            );
            (AppConfig::default(), Some(msg))
        }
    }
}

/// Menyimpan `config.toml` secara atomik (`config.toml.tmp` → flush/sync → `rename`) ke folder data.
pub fn save_config(data_root: &Path, config: &AppConfig) -> Result<(), crate::ModelError> {
    let text = toml::to_string_pretty(config).map_err(|e| crate::ModelError::ConfigParse {
        reason: e.to_string(),
    })?;
    atomic_write_text(&data_root.join("config.toml"), &text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataLayout;

    #[test]
    fn defaults_follow_requirements_and_roundtrip() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.theme, Theme::Light);
        assert!(!cfg.auto_start_with_windows, "auto-start default OFF");
        assert!(!cfg.mini_floating_toolbar, "mini toolbar default OFF");
        assert!(!cfg.pdf_subfolder_by_year, "PDF datar di pdfs/ default");
        assert_eq!(cfg.word_hotkey.label(), "Alt+M");
        assert_eq!(UiLanguage::Indonesian.display_name(), "Indonesia");
        assert_eq!(UiLanguage::English.display_name(), "English");
        assert!(string_enum_check_all_hotkeys());
    }

    fn string_enum_check_all_hotkeys() -> bool {
        HotkeyPreset::all()
            .iter()
            .all(|h| HotkeyPreset::from_str_opt(h.label()) == Some(*h))
            && HotkeyPreset::from_str_opt("Alt+Shift+M") == Some(HotkeyPreset::AltShiftM)
            && HotkeyPreset::from_str_opt("Ctrl+Shift+M") == Some(HotkeyPreset::CtrlShiftM)
            && HotkeyPreset::from_str_opt("F9") == Some(HotkeyPreset::F9)
    }

    #[test]
    fn save_and_load_preserve_polite_email_and_keys_locally() {
        let dir = std::env::temp_dir().join(format!("sitasirs-cfg-{}", crate::generate_short_id()));
        let layout = DataLayout::new(&dir);
        layout.ensure_initialized().expect("init data dir");
        let cfg = AppConfig {
            polite_pool_email: "researcher@example.com".to_string(),
            openalex_api_key: "kunci-uji-lokal-sah".to_string(),
            theme: Theme::Sepia,
            language: UiLanguage::English,
            ..AppConfig::default()
        };
        save_config(&dir, &cfg).expect("simpan config");
        let (loaded, warn) = load_config(&dir);
        assert!(warn.is_none());
        assert_eq!(loaded, cfg);
        assert!(
            !loaded.safe_log_summary().contains("kunci-uji-lokal-sah"),
            "API key tidak boleh muncul di ringkasan log"
        );
        assert!(!loaded.safe_log_summary().contains("researcher@example.com"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn api_key_tidak_tersimpan_sebagai_teks_biasa_bila_dpapi_tersedia() {
        let dir = std::env::temp_dir().join(format!(
            "sitasirs-cfg-secret-{}",
            crate::generate_short_id()
        ));
        let layout = DataLayout::new(&dir);
        layout.ensure_initialized().expect("init data dir");
        let cfg = AppConfig {
            openalex_api_key: "kunci-openalex-rahasia".to_string(),
            semantic_scholar_api_key: "kunci-s2-rahasia".to_string(),
            ..AppConfig::default()
        };
        save_config(&dir, &cfg).expect("simpan config");
        let teks = fs::read_to_string(dir.join("config.toml")).expect("baca config.toml");
        if crate::secret::proteksi_tersedia() {
            assert!(
                !teks.contains("kunci-openalex-rahasia") && !teks.contains("kunci-s2-rahasia"),
                "API key tidak boleh tertulis sebagai teks biasa: {teks}"
            );
            assert!(
                teks.contains(crate::secret::PREFIX),
                "nilai harus berawalan DPAPI"
            );
        } else {
            // Non-Windows: tidak ada DPAPI tanpa dependensi tambahan; hanya izin berkas `0600`
            // yang melindungi. Perilaku ini sengaja diuji apa adanya, bukan diklaim setara.
            assert!(teks.contains("kunci-openalex-rahasia"));
        }
        let (loaded, warn) = load_config(&dir);
        assert!(warn.is_none());
        assert_eq!(loaded.openalex_api_key, "kunci-openalex-rahasia");
        assert_eq!(loaded.semantic_scholar_api_key, "kunci-s2-rahasia");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupted_toml_never_panics() {
        let dir =
            std::env::temp_dir().join(format!("sitasirs-cfg-bad-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        fs::write(
            dir.join("config.toml"),
            b"[[[ ini bukan = = toml yang sah {{]]] \xFF",
        )
        .expect("tulis file rusak");
        let (cfg, warn) = load_config(&dir);
        assert_eq!(cfg, AppConfig::default());
        assert!(warn.is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_config_defaults_layout_fields_cleanly() {
        let dir = std::env::temp_dir().join(format!(
            "sitasirs-cfg-legacy-{}",
            crate::generate_short_id()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        fs::write(
            dir.join("config.toml"),
            "theme = \"dark\"\ncompact_rows = true\n",
        )
        .expect("tulis legacy config");
        let (cfg, warn) = load_config(&dir);
        assert!(warn.is_none());
        assert_eq!(cfg.theme, Theme::Dark);
        assert!(cfg.compact_rows);
        assert!(!cfg.compact_table_view);
        assert!(cfg.show_left_panel);
        assert!(cfg.show_right_panel);
        let _ = fs::remove_dir_all(&dir);
    }
}
