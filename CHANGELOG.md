# Changelog

Semua perubahan mencolok dicatat di file ini, mengikuti prinsip [Keep a Changelog](https://keepachangelog.com/id/1.1.0/) dengan penomoran versi proyek.

## [Unreleased]

Remediasi menyeluruh **91 temuan** `AUDIT_REPORT.md` (status per temuan + bukti run CI di `AUDIT_CHECKLIST.md`).

### Added
- **Palet perintah `Ctrl+Shift+P`** dengan 11 perintah bawaan dan pencarian dua bahasa (ID/EN).
- **Strip progres** di bawah toolbar: antrean impor PDF `n/total` + tombol batalkan, indikator putar untuk lookup massal dan sinkronisasi Word.
- **DPAPI at-rest** untuk API key OpenAlex/Semantic Scholar (`dpapi:<hex>` di `config.toml`, FFI `crypt32` tanpa dependensi baru) + migrasi otomatis berkas lama.

### Changed
- **Impor berkas asinkron:** parse **dan** tulis SQLite berjalan di thread pekerja (`WorkerJob::ImportAndSave`), UI tidak lagi membeku saat impor massal.
- **Berkas besar dipecah per fitur:** `views_dialogs/` (8 berkas), `app/` (7 berkas), `headless_ui_tests/` (7 berkas, 41 uji utuh).
- **`tray.rs` memakai crate `windows` 0.101** — tidak ada lagi deklarasi `extern "system"` atau struct `#[repr(C)]` tandingan.

### Fixed
- Indeks FTS dibangun ulang sekali per transaksi (impor 10.000 referensi 185 detik → satuan detik), undo massal memakai jalur yang sama.
- Salinan DB migrasi, `config.toml`, `instance.lock`, dan cadangan hanya dapat dibaca pemilik (`0600`) di Unix.
- IPC single-instance memakai token sesi 128-bit yang diverifikasi waktu-konstan.

## [0.13.0] — 2026-12-25

Lokalisasi Bahasa Inggris lanjutan untuk seluruh panel utama (*left sidebar*, *center table* empty state & tooltip retraksi, *right inspector*, *Verify Metadata*, *Duplicate Merger*, *Pembaca PDF*, *Alat SitasiRS*, serta *auto-sync*).

### Improved
- **Panel utama & dialog (`views_left.rs`, `views_center.rs`, `views_right.rs`, `views_dialogs.rs`, `app.rs`, `i18n.rs`):** menambahkan **47** entri terjemahan EN baru (total **717 kunci unik**, 0 duplikat, 0 `tr()` hilang) mencakup *empty state*, tooltip *drag-and-drop* koleksi, banner/tooltip peringatan retraksi, aksi PDF/OA & koleksi/tag di panel kanan, hasil audit `.docx`, *Clean Copy*, *Traveling Library*, *Duplicate Merger*, *Verify Metadata*, dan status *auto-sync* latar belakang.

## [0.12.0] — 2026-12-25

Perbaikan bug penyegaran cache pratinjau saat berpindah bahasa ID ↔ EN (`preview_cache_key`) serta penuntasan lokalisasi Bahasa Inggris pada sisa pesan error catatan, pratinjau sitasi/daftar pustaka, *Verify Metadata*, *Clean Copy*, *Traveling Library* help tooltip, impor, dan penghapusan *Smart Folder*.

### Fixed & Improved
- **Cache pratinjau mengikuti bahasa UI (`app.rs`):** `preview_cache_key` kini menyertakan `self.cfg.language`, sehingga `preview_layout_note` langsung diperbarui saat pengguna berpindah Bahasa Indonesia ↔ English tanpa perlu mengganti referensi.
- **Penuntasan lokalisasi Bahasa Inggris (`app.rs`, `views_dialogs.rs`, `views_left.rs`, `i18n.rs`):** menambahkan 15 entri terjemahan baru (total **670 kunci unik**, 0 duplikat, 0 `tr()` hilang) untuk pesan error catatan/CSL/pratinjau/verifikasi/impor/Clean Copy/Smart Folder serta 2 tooltip bantuan *info_help_dot* di *Alat SitasiRS*.
- **Tes regresi headless (`headless_ui_tests.rs`):** menambahkan `preview_cache_key_refreshes_on_language_change`.

## [0.11.0] — 2026-12-25

Penyeragaman akhir desain *Naskah* pada seluruh **16/16** jendela aplikasi (termasuk **Pembaca PDF**) serta lokalisasi Bahasa Inggris menyeluruh untuk **seluruh** pesan status, toast, progres latar belakang, pencarian PDF, dan pesan error.

### Fixed & Improved
- **Pembaca PDF bergaya *Naskah* (`views_dialogs.rs`):** diperbarui memakai bingkai *Naskah* terpadu (`title_bar(false)`, `dialog_header`, `modal_window_frame`, `modal_body_frame`) sambil tetap *resizable* & dapat digeser bebas.
- **Lokalisasi Bahasa Inggris pesan status/toast/error (`actions.rs`, `app.rs`, `views_dialogs.rs`, `i18n.rs`):** menambahkan **86 entri terjemahan baru** (total **655 kunci unik**, 0 duplikat, 0 `tr()` hilang) sehingga seluruh pesan status bar bawah, toast, progres impor/migrasi SQLite, pencarian PDF, dan pesan error tampil dalam Bahasa Inggris saat mode English aktif.
- **Tes regresi headless (`headless_ui_tests.rs`):** menambahkan `english_status_messages_and_pdf_reader_naskah_frame`.

## [0.10.0] — 2026-12-25

Penuntasan lokalisasi Bahasa Inggris menyeluruh di seluruh panel & dialog utama, penyeragaman bingkai modal *Naskah* pada **Quick Citation Picker**, serta tes regresi headless dialog Bahasa Inggris.

### Fixed & Improved
- **Quick Citation Picker (`views_dialogs.rs`):** diperbarui memakai bingkai modal *Naskah* terpadu (`title_bar(false)`, `dialog_header`, `modal_window_frame`, `modal_body_frame`, posisi tengah layar).
- **Lokalisasi Bahasa Inggris 100% UI (`views_dialogs.rs`, `views_center.rs`, `views_menu.rs`, `views_right.rs`, `i18n.rs`):** menambahkan 44 entri terjemahan baru (**569 kunci unik**, 0 duplikat, 0 hilang) mencakup panel catatan **Pembaca PDF**, peringatan **Verify Metadata**, pesan kosong **Merger Duplikat**, seluruh label/hint/tombol `Browse...`/`Simpan ke...`/`Simpan sebagai...`/`Impor Zotero`/`Impor Mendeley` di **Alat SitasiRS**, 4 tombol empty-state **Panel Tengah**, menu koleksi **Menu**, dan seluruh tombol/tooltip/label halaman di **Panel Kanan**.
- **Tes regresi headless (`headless_ui_tests.rs`):** menambahkan `english_mode_renders_all_core_dialogs_cleanly` untuk memastikan `Quick Citation Picker` dan seluruh 5 dialog koleksi/konfirmasi merender bersih dalam mode Bahasa Inggris.

## [0.9.0] — 2026-12-22

Penyeragaman penuh desain modal *Naskah* pada seluruh dialog koleksi & konfirmasi, perbaikan bug `Enter` pada *Ganti Nama Koleksi*, serta pelengkapan lokalisasi Bahasa Inggris pada **Quick Citation Picker**, dialog koleksi/konfirmasi, menu konteks sidebar kiri, strip filter panel tengah, dan tombol edit tag panel kanan.

### Fixed
- **Bug `Enter` di *Ganti Nama Koleksi* (`views_extras.rs`):** memeriksa `(te.lost_focus() || te.has_focus())` dan mencegah submit bila nama masih kosong.
- **Penyeragaman desain modal *Naskah* (`views_extras.rs`):** 5 dialog (`Koleksi Baru`, `Ganti Nama Koleksi`, `Konfirmasi Hapus Koleksi`, `Konfirmasi Kosongkan Sampah`, dan `Konfirmasi Hapus Permanen`) kini memakai bingkai *Naskah* terpadu (`title_bar(false)`, `dialog_header`, `modal_window_frame`, `modal_body_frame`, posisi tengah layar).
- **Lokalisasi Bahasa Inggris menyeluruh (`views_dialogs.rs`, `views_extras.rs`, `views_left.rs`, `views_center.rs`, `views_right.rs`, `i18n.rs`):** seluruh teks, hint, peringatan retraksi, dan tombol di **Quick Citation Picker**, 5 dialog koleksi/konfirmasi, menu konteks koleksi di sidebar kiri, strip filter/panduan panel tengah, serta tombol `Ubah daftar Tag…` panel kanan kini diterjemahkan penuh ke Bahasa Inggris.

## [0.8.0] — 2026-12-21

Navigasi keyboard penuh di dalam Pembaca PDF, perbaikan pemicu `Enter` pencarian PDF, serta lokalisasi Bahasa Inggris menyeluruh pada panel tengah, dialog Quick Add, Tentang SitasiRS, dan Pintasan Keyboard.

### Added
- **Pintasan keyboard Pembaca PDF (`views_dialogs.rs`):** `←`/`PgUp` dan `→`/`PgDn` untuk pindah halaman, `Home`/`End` ke halaman awal/akhir, serta `Ctrl+=`, `Ctrl+-`, dan `Ctrl+0` untuk memperbesar, memperkecil, dan mereset zoom `100%` (nonaktif saat mengetik di kolom teks), lengkap dengan tooltip pada tombol toolbar PDF.
- **Lokalisasi Bahasa Inggris penuh (`views_center.rs`, `views_extras.rs`, `views_dialogs.rs`, `i18n.rs`):** seluruh label, hint, dropdown filter status/urutan, tombol hapus pencarian, dialog **Quick Add**, **Tentang SitasiRS**, dan **Pintasan Keyboard & Tips** kini diterjemahkan penuh saat bahasa aplikasi diatur ke *English*.
- **Tes regresi headless (`headless_ui_tests.rs`):** `pdf_reader_keyboard_navigation_and_zoom_shortcuts`.

### Fixed
- **Pencarian PDF dengan tombol `Enter` (`views_dialogs.rs`):** memeriksa `r.lost_focus() || r.has_focus()` sehingga menekan `Enter` di kolom *Cari di PDF* selalu menjalankan pencarian.

## [0.7.0] — 2026-12-21

Persistensi penuh preferensi tata letak antarmuka di `config.toml`, penutupan seluruh jalur penelanan error diam-diam pada penyimpanan/lampiran/tema, serta umpan balik toast instan untuk pencarian PDF Open Access tanpa DOI.

### Added
- **Persistensi tata letak UI (`core-model/config.rs`, `app.rs`, `views_center.rs`, `views_menu.rs`, `views_rail.rs`):** pilihan tampilan **Kartu Editorial / Tabel Kompak** (`compact_table_view`) serta status tampil **Panel Kiri** (`show_left_panel`) dan **Panel Kanan** (`show_right_panel`) kini otomatis tersimpan ke `config.toml` dan tetap bertahan setelah aplikasi dimulai ulang. Berkas `config.toml` versi lama tetap kompatibel mundur lewat `#[serde(default)]`.
- **Tes regresi baru:** `legacy_config_defaults_layout_fields_cleanly` (`core-model`) dan `layout_view_mode_and_panel_visibility_persist_across_restart` (`desktop-ui`).

### Fixed
- **Pelestarian preferensi layout saat menyimpan Pengaturan (`app.rs`):** `save_settings_draft()` tidak lagi menimpa mode tampilan dan visibilitas panel kiri/kanan dengan nilai draft lama.
- **Penanganan error eksplisit (`app.rs`, `views_rail.rs`):** menghapus `let _ =` diam-diam pada penyimpanan tema Activity Rail, `add_to_collections`, `set_reference_tags`, pembukaan `pdf_reader`, dan `rename_pdf_attachment` sehingga kegagalan selalu terlihat di status bar.
- **Umpan balik toast OA (`views_right.rs`):** mengklik **Unduh PDF Open Access** pada referensi tanpa DOI kini menampilkan toast langsung agar pengguna segera mengetahui penyebabnya.

## [0.6.0] — 2026-12-21

Audit menyeluruh seluruh menu, submenu, tombol, pintasan keyboard, dialog, dan elemen UI *Naskah* — memastikan tidak ada kontrol dekoratif, kode mati, atau ketidaksesuaian perilaku.

### Fixed
- **Pemilih gaya CSL di *title bar* (`views_menu.rs`):** label `CSL: …` yang sebelumnya statis kini menjadi dropdown interaktif nyata untuk langsung mengganti gaya sitasi aktif atau membuka folder gaya CSL.
- **`Quick Citation Picker` → `Salin Sitasi` (`views_dialogs.rs`):** menyamakan perilaku dengan *Sisipkan ke Word* — bila pengguna menyorot hasil tanpa menekan `+`, tombol **Salin Sitasi** kini ikut menyalin baris yang sedang disorot dan menampilkan toast konfirmasi.
- **Kartu Editorial (`views_center.rs`):** mengonsumsi `pending_scroll_row` agar navigasi panah atas/bawah serta referensi baru selalu menggulir kartu ke tengah layar; chip DOI pada kartu kini menghormati opsi `doi_as_url` (`https://doi.org/…` vs `doi:…`).
- **Pintasan keyboard & tombol `Escape` (`views_menu.rs`):** `Escape` kini menutup seluruh modal aktif dari yang teratas (`Quick Add`, `Manual Add`, `Alat SitasiRS`, `Gabungkan Duplikat`, `Verifikasi Metadata`, `PDF Reader`, `Koleksi Baru/Ganti Nama`, dialog konfirmasi); `Ctrl+F`/`Ctrl+K` tidak lagi mencuri fokus di belakang modal terbuka; `Delete` aman saat tidak ada item terpilih.
- **Menu & konsistensi label (`views_menu.rs`, `views_extras.rs`, `i18n.rs`):** menghapus fungsi mati `ui_menu_bar` beserta impor tak terpakai, meratakan submenu tunggal `Impor dari Zotero / Mendeley (.sqlite)…`, menambah opsi **Tampilan Kartu Editorial / Tabel Kompak** di menu `Tampilan`, memperbaiki label **Tampilan Baris Padat**, menampilkan pintasan `Ctrl+,` pada `Pengaturan…`, menyelaraskan `Ctrl+N / Ctrl+Shift+A` di seluruh menu & dialog pintasan, mengaktifkan `Koleksi Baru…` di submenu `Tambahkan ke Koleksi`, serta menggunakan jumlah `ids.len()` yang tepat pada indikator item terpilih.
- **Activity Rail & sidebar (`views_rail.rs`, `views_left.rs`):** tombol modal pada Activity Rail (`Quick Add`, `Kutip Cepat`, `Alat & Audit`, `Duplikat`, `Pengaturan`) kini berfungsi sebagai toggle buka/tutup; `delete_smart_folder` menangani error SQLite dengan benar alih-alih menampilkan toast sukses palsu.

### Added
- **Pengujian regresi headless (`headless_ui_tests.rs`):** `escape_closes_modals_ctrl_f_blocked_when_modal_open_and_cards_consume_scroll`.

## [0.5.0] — 2026-12-21

Perombakan menyeluruh antarmuka ke bahasa desain orisinal **"Naskah"** (Editorial Scholarly Atelier) — menjauh dari tata letak klasik bergaya Zotero dengan tetap mempertahankan 100% fungsi yang ada.

### Added
- **Activity Rail vertikal `52 px` (`views_rail.rs`):** navigasi cepat satu klik berisi monogram `SR`, tombol **Pustaka**, **Quick Add** beraksen teal, **Kutip Cepat (Word)**, **Alat & Audit**, **Gabungkan Duplikat**, serta utilitas bawah (**Siklus Tema Terang → Gelap → Sepia**, **Panel Detail**, **Pengaturan**) dengan indikator aktif beranimasi halus.
- **Tampilan ganda *Kartu Editorial* ↔ *Tabel Kompak* (`views_center.rs`, `state.rs`):** kartu editorial bervirtualisasi (`ScrollArea::show_rows`) kini menjadi tampilan default dengan garis aksen kiri aktif, hierarki judul/penulis/jurnal yang lega, micro-pill status (`Terverifikasi`, `Perlu Cek`, `Belum Jelas`, `Retraksi`, `PDF`), chip DOI, serta paritas penuh interaksi (klik pilih & buka panel kanan, `Ctrl`/`Shift` multi-select, klik ganda buka PDF/edit, seret ke koleksi, dan menu konteks klik kanan).
- **Ikon vektor baru (`icons.rs`):** menambah `Menu`, `LayoutCards`, `LayoutTable`, dan `Layers` yang tajam di semua DPI tanpa risiko glyph hilang.
- **Pengujian headless baru (`headless_ui_tests.rs`):** `naskah_view_mode_switches_cards_and_table_and_all_themes_render` memverifikasi default *Kartu Editorial*, perpindahan *Cards ↔ Table*, dan render bersih ketiga tema.

### Changed
- **Palet *Botanical Archival Teal* "Naskah" (`theme.rs`):** tiga tema editorial terkalibrasi — **Terang (*Kertas Arsip*)**, **Gelap (*Batu Malam*)**, dan **Sepia (*Buku Klasik*)** — seluruh pasangan teks/latar/aksen melampaui WCAG AA (5.01:1 – 15.50:1).
- **Header terpadu dengan tombol `Menu` (`views_menu.rs`, `app.rs`):** menghapus strip menu teks 7 kolom klasik (`Berkas Edit Tampilan Koleksi Word Alat Bantuan`) dan menyatukan seluruh menu tersebut ke dalam satu dropdown `Menu` berikon vektor pada *title bar* `38 px` beserta indikator gaya CSL aktif.
- **Kartu kutipan editorial di Panel Kanan (`views_right.rs`):** pratinjau sitasi/bibliografi kini tampil sebagai blok kutipan beraksen garis kiri teal yang tenang.
- **Lokalisasi (`i18n.rs`):** menambahkan terjemahan bahasa Inggris untuk seluruh kontrol dan tooltip baru pada `v0.5.0`.

## [0.4.0] — 2026-12-21

Pembaruan besar desain antarmuka, kenyamanan visual, tata letak dialog, dan seleksi tabel berdasarkan umpan balik langsung penggunaan Windows Desktop.

### Fixed
- **Seleksi baris tabel & Panel Detail (`views_center.rs`):** mengklik baris mana pun di tabel kini selalu menampilkan panel detail/pratinjau di sisi kanan secara otomatis (`show_right_panel = true`). Menghapus `.sense(Sense::hover())` pada sel label agar klik tepat di atas teks judul/penulis/tahun/jurnal tidak pernah meleset.
- **Dialog `Verifikasi Metadata (Side-by-Side)` (`views_dialogs.rs`):** dibangun ulang sebagai modal terpusat yang responsif dengan header proporsional. Saat tidak ada pratinjau PDF, lebar penuh diberikan ke tabel perbandingan; mengganti baris tetap `48 px` dengan `egui::Grid` berbungkus otomatis agar **Abstrak** tidak terpotong dan **DOI** terbaca wajar tanpa jarak antar-karakter melebar. Tombol aksi berubah sesuai konteks (**Terapkan Perubahan** vs **Terapkan & Lampirkan PDF**).
- **Ukuran *title bar* seluruh dialog (`widgets.rs`, `views_dialogs.rs`, `views_extras.rs`):** menambahkan komponen header modal kompak (`36 px`) tanpa bingkai OS pada `Tentang SitasiRS`, `Verifikasi Metadata`, `Gabungkan Duplikat`, `Alat SitasiRS`, `Tambah Referensi Cepat`, `Tambah Referensi Manual`, `Smart Folder Baru`, dan `Pintasan Keyboard & Tips`.

### Changed
- **Palet warna nyaman di mata (`theme.rs`):** menyempurnakan tema **Gelap** (grafit hangat, tanpa silau biru tajam), **Terang** (kertas netral dengan pemisahan panel jelas), dan **Sepia** (kertas buku hangat), sambil menjaga kontras teks WCAG AA ≥ 4.5:1 di seluruh kombinasi.
- **Ikon vektor modern (`icons.rs`, `views_left.rs`, `views_menu.rs`):** menaikkan bobot optik garis ikon serta menambah ikon baru (`FileX`, `AlertCircle`, `Calendar`, `BookOpen`, `Zap`) sehingga ketujuh *Smart Folder* bawaan memiliki ikon yang berbeda dan mudah dikenali.
- **Konsistensi bahasa & tampilan final:** menyamakan label menu **Berkas** dan **Alat**, menampilkan label **Terverifikasi**, tipe referensi ramah pengguna (`Artikel Jurnal`, `Buku`, `Prosiding`, dll.), dan nama gaya sitasi (`APA 7th`, `IEEE`, dll.); menambahkan tombol **Detail** langsung di toolbar kanan; menghapus tooltip pemindahan jendela yang mengganggu serta teks catatan internal dari dialog `Tentang SitasiRS`.

## [0.3.0] — 2026-12-21

Rilis besar dengan **PDFium tertaut statis langsung di dalam `SitasiRS.exe`** (tanpa `pdfium.dll` terpisah), **baki sistem Windows**, **antarmuka tanpa bingkai (*frameless custom title bar*) yang dipoles**, serta perbaikan menyeluruh hasil audit penuh seluruh 11 crate.

### Added
- **PDFium statis tunggal (`SitasiRS.exe`):** `pdfium.lib` (`kernoeb/pdfium-static` `chromium/8196`, `+crt-static`) tertaut langsung di dalam biner rilis Windows. Paket portabel `.zip` berisi tepat 6 berkas flat tanpa `pdfium.dll`.
- **Baki sistem Windows (*system tray*) & pemulihan *single-instance*:** aplikasi dapat berjalan siap di latar belakang untuk pintasan `Alt+M`; menjalankan instance kedua langsung memulihkan & memfokuskan jendela yang aktif.
- **Ekstraksi metadata XMP murni Rust (`pdf-pipeline/src/xmp.rs`):** membaca `prism:doi`, `pdfx:doi`, `dc:identifier`, `dc:title`, dan `dc:creator` dari paket XMP tertanam di PDF (dengan unit test).
- **Logger diagnostik berotasi (`core-model/src/logger.rs`):** `<data_root>/logs/sitasirs.log` (1 MB × 3 arsip) dengan penyamaran otomatis rahasia (`Bearer`, `api_key=`, `x-api-key`) terintegrasi di startup, konfigurasi, worker, dan shutdown.
- **UI *Smart Folder* kustom:** tombol `+` di samping header **Smart Folder** membuka modal **Smart Folder Baru** (7 preset filter bawaan) dan klik kanan memungkinkan penghapusan folder kustom (folder `builtin-` terlindungi).
- **Alat produktivitas peneliti:** tombol 1-klik **Tukar Nama** penulis (`swap_person_parts`), **Sentence case** & **Title Case** (`to_sentence_case` / `to_title_case`), **Terima Semua Hijau (DOI Lengkap)**, **Lookup Metadata Massal (Maks. 10)**, serta **Tangkap PDF Terbaru dari Downloads**.
- **Pintasan keyboard baru:** `Ctrl+K` (fokus pencarian), `Ctrl+N` (Tambah Cepat), dan `Ctrl+,` (Pengaturan Aplikasi).
- **Widget bantuan `(?)` & penyempurnaan visual:** tombol `info_help_dot` untuk menyembunyikan istilah teknis ke dalam *tooltip*, garis pemisah header kolom tabel referensi, serta pembaruan `README.md` dan `README_PORTABLE.txt`.
- **Pengujian baru:** total **25 test integrasi UI headless** dan **134+ test otomatis** di seluruh workspace (termasuk regresi DOI berkutip kurawal, rotasi logger, isolasi API key, arXiv polos, retry backoff, dan XMP).

### Fixed
- **`id-norm` (kritis — panic UTF-8):** memperbaiki `strip_surrounding_wrappers` yang sebelumnya mengiris `t[1..]` pada kutip kurawal multi-byte (`“...”`) sehingga berpotensi `panic!` saat menempel DOI dari Word/PDF; menambahkan proteksi batas byte Unicode di `citekey.rs`.
- **`word-bridge-win`:** memakai `Paragraph.Format` (fallback `Paragraph.Range.ParagraphFormat`) untuk *hanging indent*, `get_prop("Duplicate")` alih-alih `call_method`, reset `Superscript`/`Subscript` ke `0`, mempertahankan `BusyOrRejected` di `ctx_err()`, menghubungkan `run_with_retry` (`RetryPolicy`) ke `StaBridgeHandle::run_sync`, serta menghapus kode non-busy `0x8004_0171`.
- **`net-lookup` (keamanan & akurasi):** isolasi host untuk `x-api-key` Semantic Scholar dan `Authorization: Bearer` OpenAlex, meneruskan `?api_key=` pada pencarian judul OpenAlex, menambahkan `mailto:` di `User-Agent` dan lookup DOI Crossref saat email *polite pool* valid terisi, deteksi arXiv ID modern polos (`YYMM.NNNN`/`YYMM.NNNNN`/`vN`), dan status jujur `NeedsReview` untuk *fallback* pencarian judul.
- **`desktop-ui`:** mengganti `panic!` saat `LibraryDb::open()` gagal dengan dialog pemilihan folder alternatif (`SitasiRsApp::try_new()`), dan menghapus `.expect()` pada spawn thread worker.
- **`formats` & `storage`:** `normalize_access_date` tidak lagi mengarang tahun `2024` bila input bukan angka tahun valid; rentang perangkat terlarang Windows diperketat menjadi `COM1..=COM9` dan `LPT1..=LPT9`.

### Known Limits (`needs-manual-uat`)
- Uji terima interaktif pada **Windows + Microsoft Word Desktop asli** (COM *Field Shading*, *hanging indent* langsung, fokus `Alt+M`, UIPI *Run as Admin*, dan inspeksi visual tema/baki sistem) tetap berstatus `needs-manual-uat`.

## [0.2.0] — 2026-12-20

Rilis portabel Windows x64 **`v0.2.0` telah terbit dan asetnya terverifikasi terunggah** di **[https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0)** (`draft: false`, `prerelease: false`). Tag **`v0.2.0` adalah annotated tag** (objek tag `ec1ebe1e535bf18c7c0ddf8b482498c567d0304f`) yang menunjuk commit `ea4cbe309d67b5b4cb8b54039b4a1b0fd5df1c08`. Kode pada commit ini lulus `ci.yml` penuh (`lint-audit-ubuntu`, `test-core-ubuntu`, `build-and-test-windows` semuanya `completed/success`) pada run branch [`50633713904`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50633713904) dan run tag [`50634455625`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50634455625). Build `--release` Windows, pengemasan 6 file flat, seluruh *smoke test* headless, publikasi rilis, dan verifikasi aset dijalankan serta lulus (`completed/success`) melalui [`release-windows.yml` run `50634455667`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50634455667) pada runner `windows-latest`.

**Artefak rilis nyata yang terunggah (`state: uploaded` menurut API GitHub):**
- **`SitasiRS-v0.2.0-windows-x64-portable.zip`** (`14.036.155` byte / `14,036,155` byte) — berisi tepat 6 file flat (`SitasiRS.exe`, `pdfium.dll`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `LICENSE-MIT`, `LICENSE-APACHE`). SHA-256 terverifikasi dari dua sumber independen (`digest` aset zip di API GitHub dan hash `Get-FileHash` di catatan rilis yang ditulis workflow dari `SHA256SUMS.txt`):
  `2c4c7199f310da27229a6ed0b9e360c8c5d1bcb07b6496d253fa6a633a627ce7`
- **`SHA256SUMS.txt`** (`107` byte) — berisi persis satu baris checksum di atas (`2c4c7199f310da27229a6ed0b9e360c8c5d1bcb07b6496d253fa6a633a627ce7  SitasiRS-v0.2.0-windows-x64-portable.zip` + newline `\n`); SHA-256 dari 107 byte tersebut cocok byte-per-byte dengan field `digest` aset `SHA256SUMS.txt` di API GitHub (`sha256:fd5cfc171ca2ca44b5842058149d460f921216e57f273ebdc3b70fdd7cc8bcf6`).

Rilis `v0.1.0` beserta seluruh bukti, tag annotated `v0.1.0`, dan checksum-nya (`1e7fa622ce2701ddc57d27f7a9d917fb5699127fab5794991c8a0acdf0b660f1`) tetap tersedia dan utuh di bagian bawah.

### Added
- **Kerangka jendela gaya Mendeley/Zotero yang bersih (palet warna lama & ukuran sudut konsisten 4–6 px):** menu bar 7 menu (File, Edit, Tampilan, Koleksi, Word, Tools, Bantuan) dengan ikon vektor `Painter` dan pintasan keyboard, toolbar ikon 44 px, status bar bawah, panel kiri (`238` px bawaan) dan panel kanan (`368` px bawaan) yang bisa di-*collapse*/dibuka lagi, serta *drop overlay* penuh saat menyeret file ke jendela aplikasi.
- **Tabel pusat virtualisasi `TableBuilder` (tinggi baris `26` px, tepat 5 kolom: Status, Judul, Penulis, Tahun, Jurnal):** header sortable Judul/Penulis/Tahun/Jurnal dengan penanda urut naik/turun, lebar kolom dapat diubah (`resizable`), *striped row*, indikator garis aksen 3 px untuk baris *primary*, tooltip baris berisi judul, penulis, DOI, dan status verifikasi, serta *badge* merah `Retraksi` khusus di samping judul bila status retraksi bukan `None` (status verifikasi dan penanda retraksi dipisah jujur).
- **Seleksi dan aksi multi-item standar:** klik (pilih satu), `Ctrl+Klik` (tambah/kurangi item dari pilihan), `Shift+Klik` (pilih rentang dari *anchor*), menu konteks baris lengkap (Sisipkan ke Microsoft Word, Salin Sitasi, Salin DOI, Buka DOI/URL di Browser, Buka PDF bila ada lampiran, Edit Metadata, Verifikasi Metadata Online, Masukkan ke Koleksi, Keluarkan dari Koleksi Ini, dan aksi Sampah/Pulihkan/Hapus Permanen sesuai mode *Trash*).
- **Drag-and-drop referensi ke koleksi di panel kiri:** `Sense::click_and_drag` dan payload `DragRefsPayload` membawa seluruh baris terpilih bila baris yang ditarik termasuk pilihan (urutan tampil), dan melepasnya pada baris koleksi di sidebar memanggil penambahan ke koleksi tersebut (`add_ids_to_collection`) tanpa menghapus referensi dari pustaka.
- **Sidebar koleksi & tampilan pintar baru:** pohon koleksi bersarang dengan *indentasi* berdasarkan `depth`, *chevron* expand/collapse, breadcrumb jalur koleksi (` › `) pada header konteks, penghitung jumlah item per baris folder/tag, akses cepat All/Unfiled/Recent/Smart Folders/Tag/Retraksi/Sampah, seksi sidebar yang bisa di-*collapse* (Pustaka, Koleksi, Smart Folder, Tag), tombol aksi `+` koleksi baru, dan *drop target* koleksi untuk drag-and-drop.
- **Pencarian lokal instan dengan normalisasi DOI (`logic.rs` + `id-norm`):** mendukung tempel langsung `https://doi.org/...`, `http://dx.doi.org/...`, `doi:10....` (tidak lagi gagal mencocokkan DOI karena prefiks URL seperti di `v0.1.0`) maupun multi-kata (AND antar kata) di judul, penulis (keluarga/nama depan/literal), citekey, DOI, jurnal, penerbit, tahun, URL, ISSN/eISSN, PMID, ISBN, dan tag. Chip filter status (Semua, Terverifikasi, Perlu Cek, Belum Jelas) dan tombol *Reset Filter* yang konsisten.
- **Panel kanan ber-tab (`Details`, `Notes`, `Preview`):** edit metadata referensi dengan tipe item dari daftar tipe CSL pilihan, tag (klik chip tag bernavigasi ke `Tag(...)` dan menambah tag), koleksi (menambah/mengeluarkan tanpa memaksa pindah halaman navigasi), pengelolaan catatan dengan kutipan halaman PDF, lampiran PDF, dan tab **Pratinjau** read-only untuk Sitasi, Bibliografi, BibTeX, dan RIS memakai `Label` selectable (tanpa kotak edit teks untuk sitasi/bibliografi). Untuk pratinjau Bibliografi, teks daftar pustaka murni diambil dari `b.plain_text()` dan catatan format (indentasi `pt`/`cm` & ID gaya CSL) dipisahkan di luar teks daftar pustaka.
- **Modul UI terpisah yang lebih rapi (`actions.rs`, `logic.rs`, `views_menu.rs`, `views_extras.rs`, `widgets.rs`):** jendela/menu aksi terstruktur — Quick Add lewat DOI/ISBN/PMID/arXiv/URL (`Ctrl+Shift+A`), Tambah Manual (`Ctrl+Shift+M`), *Quick Picker* sitasi Word dengan mode `Normal`, `Narrative`, `SuppressAuthor`, *PDF Reader* (zoom, navigasi halaman, pencarian teks halaman, catatan terhubung nomor halaman, dan tombol Salin Kutipan + Sitasi), *Duplicate Merger*, dialog *Verify* berdampingan (*side-by-side*) lokal vs kandidat online, *Tools* (Audit `.docx`, Clean Copy, Ekspor Pustaka, Impor/Migrasi, Pemeriksaan Retraksi, *Traveling Library*), dialog Pengaturan (tema Light/Dark/Sepia, bahasa `id`/`en` via `i18n::tr`, gaya CSL, polite pool email opsional, direktori data), *About*, dan daftar *Keyboard Shortcuts*.
- **Ikon vektor prosedural murni `Painter` (`icons.rs`):** 45 varian `IconKind` digambar dengan `Painter` (tanpa berkas `.svg`/`.png` baru, tanpa emoji) sehingga konsisten dengan palet warna Light/Dark/Sepia yang sudah lulus rasio kontras WCAG AA.

### Fixed
- **Penelusuran item baru setelah impor atau tambah cepat/manual (`reveal_added_item` & alur `ImportFileParsed`):** setelah impor `.bib`/`.ris`/CSL-JSON/dll. atau penambahan lewat pencarian metadata online, aplikasi membersihkan filter yang menghalangi tampilan, mengarahkan navigasi ke koleksi target (atau ke `All` bila item tidak tampil di scope awal), menyegarkan tampilan, mencentang/memilih item yang baru ditambahkan (untuk impor berkas, mencocokkan DOI yang baru diimpor lewat `normalize_doi`), dan melakukan *scroll* ke baris pertama hasil tambahan (`pending_scroll_row` / `scroll_to_row`).
- **Konsistensi seleksi dan detail panel kanan (`reconcile_checked_primary`):** saat navigasi/filter diubah, `checked_ids` hanya menyimpan ID yang benar-benar ada di baris yang tampil (item hantu hilang), `selected_id` disesuaikan ke baris terpilih yang tampil atau baris pertama tampilan, dan tidak lagi memaksa mencentang baris pertama ke dalam himpunan pilihan multi-item.
- **Urutan sort header tabel benar-benar memicu pengurutan ulang:** klik header kolom mengatur `sort_col`/`sort_asc` dan mengaktifkan `filter_dirty` agar `recompute_visible()` langsung dijalankan pada frame itu juga (sebelumnya perubahan `sort_col` tidak mengatur `filter_dirty`).
- **Penarikan (drag) baris tabel aktif bersamaan dengan klik ganda & menu konteks:** `TableBuilder` memakai `Sense::click_and_drag()` agar `drag_started()` dan `dnd_set_drag_payload` benar-benar dapat terpanggil (sebelumnya hanya `Sense::click()` sehingga *drag payload* tidak pernah terkirim).
- **Toolbar/filter/ikon kecil lain:** lebar baris menu seragam sehingga label & pintasan sejajar rapi, *chevron* sisi kiri dapat diklik dengan zona klik akurat tanpa memicu dua kali pembalikan status *expanded*, visibilitas tombol "Reset Filter" konsisten dengan filter pencarian/status yang aktif, dan pinjaman `&mut bool` (`is_open`) dialog Quick Add / koleksi baru / ganti nama koleksi tidak lagi memicu bentrok pinjaman mutable (`E0499`) pada window `.open(&mut is_open)`.
- **Penyegaran cache pratinjau:** `select_reference` mengosongkan `preview_cache_key` sehingga pratinjau CSL/BibTeX/RIS diperbarui ketika referensi terpilih berganti.

### Verifikasi & Batas Uji (Kejujuran)
- Versi paket dinaikkan ke `0.2.0` di `[workspace.package]` (diwarisi 12 crate lokal `version.workspace = true` dan diperbarui di `Cargo.lock` untuk ke-12 paket lokal tanpa `source`; tiga crate pihak ketiga `0.1.0` yang memiliki `source` crates.io tidak disentuh). String smoke `--version` di `ci.yml` dan `release-windows.yml` disesuaikan ke `SitasiRS 0.2.0` (yang dibaca dari `env!("CARGO_PKG_VERSION")`).
- Verifikasi otomatis diserahkan ke **GitHub Actions (`ci.yml` dan `release-windows.yml` pada runner `windows-latest` / `ubuntu-latest`)**: `cargo fmt --check`, `verify_rust_only`, `cargo deny check`, `clippy --workspace -D warnings` (Ubuntu inti & Windows seluruh workspace), `cargo test` (Ubuntu inti & Windows seluruh workspace termasuk 8 unit test murni baru di `logic.rs` dan test `desktop-ui` lainnya), build rilis Windows, serta 3 smoke headless (`--version`, `--self-check --data-dir`, dan mode `PORTABLE_MODE.txt`) pada paket 6 file.
- **GUI desktop (`egui`/`eframe`), keterbacaan visual tata letak, drag-and-drop manual dengan mouse, dan interaksi langsung dengan Microsoft Word Desktop asli (`Alt+M`, Field Shading abu-abu, `Alt+F9`, `Ctrl+Z`, KeyTip, UIPI) berstatus `needs-manual-uat`** — tidak diklaim telah diuji secara visual/interaktif oleh CI headless. Langkah UAT tersedia di `docs/UAT_CHECKLIST_WINDOWS_WORD.md`.
- *System tray* Windows dan *mini floating toolbar* Word tetap `planned` (belum diimplementasikan pada `v0.2.0` maupun `v0.1.0`).

## [0.1.0] — 2026-12-20
Rilis portabel Windows x64 **`v0.1.0` telah terbit** di **[https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0)** dari commit tag `3ea6c38c63e308e6c8fd676856f928c6b3f9e89a` (kode aplikasi yang sama dengan commit `915c23a0617637e9816ffdc1679fe747142972c9` yang lulus `ci.yml` pada run [`50615349073`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50615349073)). Build, *packaging* 6 file datar, dan seluruh *smoke test* headless dijalankan serta lulus di GitHub Actions runner `windows-latest` melalui [`release-windows.yml` run `50618350949`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50618350949) (`completed/success`).

**Artefak rilis nyata yang terunggah:**
- **`SitasiRS-v0.1.0-windows-x64-portable.zip`** (`13.611.126` byte) — berisi tepat 6 file flat: `SitasiRS.exe`, `pdfium.dll`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `LICENSE-MIT`, `LICENSE-APACHE`.
- **`SHA256SUMS.txt`** (`107` byte) — checksum SHA-256 resmi:
  `1e7fa622ce2701ddc57d27f7a9d917fb5699127fab5794991c8a0acdf0b660f1  SitasiRS-v0.1.0-windows-x64-portable.zip`

### Added (terverifikasi otomatis di CI `ci.yml` run `50615349073`)
- **Workspace Rust (`resolver = "2"`, 12 member)** dan `Cargo.lock` ter-commit; lisensi `MIT OR Apache-2.0` (`deny.toml` memeriksa lisensi, sumber crates.io, dan versi ganda).
- **`core-model` & `id-norm`:** resolusi mode portabel (`--data-dir` → `PORTABLE_MODE.txt` di samping `.exe` → `<exe>/data/` → `%LOCALAPPDATA%\SitasiRS`), tulis atomik `.tmp`+`sync_all`+rename, sanitasi path relatif anti-`..`, guard satu instance via IPC loopback, normalisasi DOI/ISBN/ISSN/PMID/arXiv, normalisasi gelar & nama Indonesia, generator citekey deterministik, pengubah kapitalisasi judul.
- **`storage`:** SQLite `bundled` WAL + FTS5 dengan migrasi berversi, koleksi bersarang, tag berwarna, smart folders, catatan ter-link halaman, *Trash*, *Undo/Redo*, *backup/restore* JSON, *import* PDF dengan hash SHA-256, `PRAGMA wal_checkpoint(TRUNCATE)` saat keluar.
- **`formats` & `net-lookup`:** impor/ekspor BibTeX/BibLaTeX, RIS, ENW, NBIB, CSL-JSON, Hayagriva YAML dengan uji *round-trip*, migrasi salinan `.sqlite` Zotero/Mendeley (dibuka *read-only*); *lookup* Crossref, DataCite, OpenAlex, Unpaywall, PubMed, arXiv, Semantic Scholar, Open Library/Google Books, ekstraktor meta tag HTML OJS, rate limiter, backoff, batas ukuran respons HTTP, pengujian HTTP lewat `wiremock`.
- **`pdf-pipeline`:** pemuatan `pdfium.dll` dari direktori executable via `pdfium-render` 0.9.7 (pemuatan dinamis runtime tanpa menaut statis), validasi `%PDF-`, metadata `/Info`/URI link, teks halaman 1–2, skor keyakinan 0–100, deteksi scan, render thumbnail RGBA, penamaan ulang aman `MAX_PATH` dan bentrok `_2`/`_3`.
- **`csl-engine`, `word-protocol`, `auditor`:** render CSL `hayagriva` 0.10.1 + `citationberg` 0.7.0 (9 berkas gaya bundel offline mencakup APA 7, APA 6, IEEE, Vancouver/NLM, Harvard, Chicago 18, MLA 9 serta locale `id-ID`/`en-US`, katalog luring 10.876 entri gaya); field Word asli `ADDIN CSL_CITATION` / `ADDIN CSL_BIBLIOGRAPHY` (`wdFieldAddin = 81`) kompatibel *traveling library* Mendeley & pembacaan Zotero, trait `WordDocumentPort` + `MockDocument` (diuji di Ubuntu & Windows), baca/tulis `.docx` (*hanging indent* & *italic* format runs, *Export Clean Copy* `.docx`); pemeriksa Retraction Watch CSV, deteksi & penggabungan duplikat non-destruktif, laporan audit kesehatan sitasi & sitasi yatim, *auto-sync* atomik `.bib`/`.yml`.
- **`word-bridge-win` (`#[cfg(windows)]`):** *late-binding* COM `IDispatch` di *worker thread* STA (`CoInitializeEx(COINIT_APARTMENTTHREADED)`), `UndoRecord` RAII (`StartCustomRecord`/`EndCustomRecord` lewat `Drop`), penanganan `RPC_E_CALL_REJECTED`, deteksi UIPI, hotkey kontekstual `Alt+M` (dan preset lain) yang hanya memicu Quick Picker bila jendela depan adalah `WINWORD.EXE`. Diuji unit logika non-COM di CI Windows; integrasi Word Desktop nyata `needs-manual-uat`.
- **`desktop-ui` (`SitasiRS`):** `egui`/`eframe` 0.38.1 tiga panel dengan `TableBuilder` tervirtualisasi, palet Light/Dark/Sepia token §6.2 WCAG AA, ikon vektor monokrom `Painter`, font `JetBrains Mono` bundel, Quick Search `Ctrl+K`, Quick Picker Word, PDF Reader + catatan halaman, Verify Metadata side-by-side, Smart Duplicate Merger, Audit/Clean Copy/Impor/Migrasi/Sinkronisasi, Pengaturan lengkap (bahasa `id`/`en` satu tabel aktif di memori), guard satu instance, dan CLI headless `--version` serta `--self-check`.
- **CI/CD $0 (`ubuntu-latest` & `windows-latest` saja):** `.github/workflows/ci.yml` (`lint-audit-ubuntu`, `test-core-ubuntu`, `build-and-test-windows` dengan `cargo deny check`, `verify_rust_only`, `cargo fmt --check`, `clippy -D warnings`, `cargo test` Ubuntu & Windows, PDFium SHA-256 terpin `chromium/8206`, headless smoke `--version` & `--self-check` portabel, artefak CI `SitasiRS-ci-windows-x64-portable.zip` retensi 14 hari) dan `.github/workflows/release-windows.yml` (tag `v*.*.*` → build release → paket 6 file datar + smoke mode portabel `./data/` → GitHub Release `SitasiRS-vX.Y.Z-windows-x64-portable.zip` + `SHA256SUMS.txt`).

### Keterbatasan yang diketahui pada v0.1.0
- Uji visual interaktif di **Microsoft Word Desktop asli** (Field Shading abu-abu, `Alt+F9`, `Ctrl+Z` di dokumen nyata, fokus `Alt+M`/KeyTip, UIPI) berstatus **`needs-manual-uat`** — Microsoft Word tidak tersedia di runner gratis `windows-latest`; prosedur lengkap di [`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md).
- Ikon dan menu *system tray* Windows serta jendela *mini floating toolbar* belum diimplementasikan di v0.1.0 (`planned` di `docs/STATE.md`).
- Paket installer `setup.exe` opsional dilewati (*skip*) demi fokus rilis zip portabel utama sesuai keputusan NON-BLOCKING di `MASTER_PROMPT.md` §7.2.
- Biner rilis belum di-*code-sign* (kebijakan $0): Windows SmartScreen dapat muncul (`More info` → `Run anyway` setelah memeriksa `SHA256SUMS.txt`).
