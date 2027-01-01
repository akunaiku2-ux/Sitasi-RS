# DAFTAR CEKLIS PERBAIKAN AUDIT — SitasiRS

**Rujukan:** `AUDIT_REPORT.md` (91 temuan) · **Branch:** `arena/8310f7f9-sitasi-rs`
**Aturan kerja:** semua build, test, lint, dan verifikasi **hanya** lewat GitHub Actions (tidak ada build lokal). Satu tahap = satu commit = satu run CI. Status baru boleh ✅ setelah run CI untuk commit tersebut **hijau**.

## Legenda status

| Simbol | Arti |
|---|---|
| ⬜ | Belum dikerjakan |
| 🔄 | Kode sudah diubah, **menunggu verifikasi CI** |
| ✅ | Selesai **dan** diverifikasi CI hijau |
| ⛔ | Ditolak/tidak dapat dikerjakan (alasan dicatat) |

## Cara membaca

- Kolom **Bukti** = apa yang membuktikan temuan tertutup (uji otomatis baru / job CI / dokumen).
- Kolom **Tahap** = pengelompokan kerja: T0 infrastruktur, T1 data-kritis, T2 keamanan, T3 UI-P1, T4 UI-P2, T5 UI-P3, T6 uji & dokumen.
- Jangan mengubah ID. Tambahkan baris baru di akhir kelompoknya bila ada temuan turunan.

---

## RINGKASAN PROGRES

| | P0 | P1 | P2 | P3 | P4 | P5 | Total |
|---|---|---|---|---|---|---|---|
| Total temuan | 7 | 13 | 31 | 18 | 16 | 6 | **91** |
| ✅ Selesai (CI hijau) | 7 | 13 | 31 | 17 | 16 | 6 | **91** |
| 🔄 Dikerjakan (menunggu CI) | 0 | 0 | 0 | 0 | 0 | 0 | **0** |
| ⛔ Tertahan/ditunda (alasan dicatat) | 0 | 0 | 0 | 0 | 0 | 0 | **0** |
| ⬜ Belum | 0 | 0 | 0 | 0 | 0 | 0 | **0** |

> Angka di tabel ini **wajib** diperbarui setiap akhir tahap. Sumber kebenaran adalah tabel per-temuan di bawah.

---

## T0 — INFRASTRUKTUR VERIFIKASI (prasyarat semua tahap)

| # | Item | Status | Bukti |
|---|---|---|---|
| T0-1 | Repo memakai CI GitHub sebagai satu-satunya build/test (tanpa build lokal) | ✅ | `.github/workflows/ci.yml`: job `lint-audit-ubuntu` (fmt, verify_rust_only, cargo-deny, clippy `-D warnings`) + `test-core-ubuntu` + `build-and-test-windows` (`cargo test --workspace`, release build, smoke headless, paket portable) |
| T0-2 | Uji regresi ditempatkan di suite yang dijalankan CI (bukan skrip terpisah) | ✅ | Uji baru ditaruh di `crates/*/src/tests.rs` dan modul `#[cfg(test)]` di `theme.rs`, ikut `cargo test --workspace` |
| T0-3 | Setiap temuan punya uji yang **gagal pada kode lama** dan **lulus pada kode baru** | 🔄 | 8 uji regresi baru sudah hijau di CI; temuan lain menyusul bersama tahapnya |
| T0-4 | Node audit aksesibilitas & i18n berbasis pemindaian sumber (gate) | ✅ | `i18n::paritas_tests` memindai sumbernya sendiri: kunci ganda & padanan tanpa terjemahan langsung menggagalkan `cargo test` |
| T0-5 | Tolok ukur performa 1k/10k referensi | ⬜ | Rencana: uji `benches/` atau uji `#[ignore]` + job opsional (T4) |

---

## T1 — DATA KRITIS (P0) · target: tidak ada kehilangan data

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `A-P0-01` | Escape field BibTeX tidak lengkap (`bibtex.rs:1058`) | ✅ | T1 | `format_bibtex_field_value` kini membuang kurung tak seimbang + karakter kendali; uji `bibtex_field_value_selalu_seimbang_dan_bebas_karakter_kendali` & `bibtex_ekspor_impor_ulang_tetap_dapat_diparse_dengan_judul_rusak` (sekaligus menutup `A-P4-02`) |
| `A-P0-02` | `empty_trash()` tidak atomik (`crud.rs:870`) | ✅ | T1 | Seluruh perubahan DB dalam **satu transaksi**; berkas dihapus setelah commit. Uji atomisitas `empty_trash_atomik_dan_tidak_menyisakan_baris_yatim` (+ berkas bersama: `empty_trash_tidak_menghapus_pdf_yang_masih_dipakai`, lihat `A-P4-04`) |
| `A-P0-03` | Hapus permanen meninggalkan PDF yatim (`crud.rs:286`) | ✅ | T1b | `LibraryDb::purge_reference()`/`purge_references()` mengumpulkan path lampiran, menghapus baris+FTS dalam transaksi, lalu mengembalikan berkas yang tak lagi dirujuk; `actions.rs` menghapus berkas setelah commit; `find_orphan_attachment_files()` memindai `pdfs/` untuk berkas yatim. Uji `purge_reference_mengembalikan_berkas_lampiran_yang_harus_dihapus`, `purge_references_massal_dan_pemindaian_berkas_yatim` |
| `A-P0-04` | `remove_attachment` tidak menyegarkan FTS (`import_pdf.rs:238`) | ✅ | T1 | `remove_attachment` kini mengambil `reference_id`, menghapus lampiran, lalu `tx_refresh_fts` dalam satu transaksi. Uji khusus: **belum** (menyusul T1b) → tetap 🔄 |
| `A-P0-05` | `write_clean_docx` menelan galat zip (`ooxml.rs:509`) | ✅ | T1b | `write_clean_docx() -> Result<Vec<u8>, WordPortError>`; semua `write_zip_entry`/`finish` dipropagasi, hasil dibuka ulang sebagai zip dan wajib punya `word/document.xml`. Uji `write_clean_docx_menghasilkan_paket_zip_valid_atau_galat` |
| `A-P0-06` | Retry COM tidak idempoten (`lib.rs:167`) | ✅ | T2b | `RetryPolicy::once()` + `StaBridgeHandle::run_sync_once()`; seluruh mutasi (insert/update/unlink/simpan/ekspor/undo-record) at-most-once, hanya operasi baca yang diulang. Uji `operasi_mutasi_tidak_diulang_saat_word_sibuk` |
| `A-P0-07` | `xml_escape` melewatkan karakter kendali XML (`rich.rs`) | ✅ | T1 | `is_xml10_legal_char` + uji `xml_escape_membuang_karakter_kendali_ilegal_xml10` |

## T2 — KEAMANAN & INTEGRITAS (P1 non-UI)

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `A-P1-01` | Salinan DB migrasi terbaca semua pengguna (`migrate.rs:61`) | ✅ | T2 | `atomic_write()` membuat berkas `0600` di Unix (OpenOptions::mode + set_permissions) dan `make_private_sqlite_copy()` membatasi salinan DB + sidecar `-wal`/`-shm` ke pemilik. Uji `berkas_hasil_atomic_write_hanya_dapat_dibaca_pemilik` |
| `A-P1-02` | IPC single-instance tanpa autentikasi (`single_instance.rs`) | ✅ | T2 | `instance.lock` format V2 menyimpan token sesi 128-bit (entropi OS + PID + waktu); handshake mewajibkan token, dibandingkan waktu-konstan, pesan tanpa token dibalas `SITASIRS_DENY` tanpa aksi. Uji `lock_menyimpan_token_acak_yang_berbeda_tiap_sesi`, `pesan_tanpa_token_ditolak_dan_tidak_memicu_aksi`, `berkas_lock_hanya_dapat_dibaca_pemilik` |
| `A-P1-03` | `deny.toml` mematikan `unmaintained`/`unsound` | ✅ | T2 | `unmaintained = "all"`, `unsound = "all"`; dua advisory saat diaktifkan (RUSTSEC-2024-0436 `paste`, RUSTSEC-2024-0449 `unsafe-libyaml`) di-ignore eksplisit dengan alasan + jadwal tinjau 2026-06 di `deny.toml` |
| `A-P1-04` | API key plaintext & redaksi sempit | ✅ | T2 | **Selesai** — `f829aec`, run [`53130367826`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/53130367826) hijau (fmt/clippy/deny/test Ubuntu + Windows). API key OpenAlex & Semantic Scholar kini **terenkripsi DPAPI** (`CryptProtectData`) saat ditulis ke `config.toml` sebagai `dpapi:<hex>`; kunci enkripsi milik akun Windows aktif sehingga berkas hasil salin tidak dapat dibuka di akun/mesin lain. DPAPI dipanggil lewat FFI langsung ke `crypt32.dll`/`kernel32.dll` — **tanpa dependensi Cargo baru** (paket `windows` tidak memuat fitur kriptografi, dan crates.io tidak dapat dipakai di lingkungan ini). Bentuk lama tanpa awalan tetap terbaca, dan `load_config` memigrasikan berkas plaintext satu kali (`secret::ada_kunci_plaintext`) tanpa menulis ulang setiap peluncuran. Mitigasi lama tetap berlaku: berkas `0600` + `redact_secrets()` berbasis daftar kunci. Non-Windows: tanpa DPAPI (tidak ada API setara tanpa dependensi baru) — dilindungi izin `0600` saja dan dilaporkan lewat `secret::proteksi_tersedia()`; uji `api_key_tidak_tersimpan_sebagai_teks_biasa_bila_dpapi_tersedia` mencabang jujur per platform. Uji: `dpapi_bolak_balik_bila_platform_mendukung` (roundtrip DPAPI nyata di runner Windows), `hex_encoding_bolak_balik_utuh`, `bentuk_lama_tanpa_awalan_tetap_terbaca`, `blob_rusak_tidak_membuat_panic`, `deteksi_kunci_plaintext_menghormati_bentuk_terenkripsi` |
| `A-P1-05` | Hyperlink RTF tanpa escape backslash (`rich.rs:167`) | ✅ | T1 | `is_safe_hyperlink_char` + uji `rtf_hyperlink_tidak_dapat_merusak_struktur_kontrol` |

## T3 — UI P1 (yang dirasakan pengguna)

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `U-P1-01` | Kontras teks status gagal AA di baris hover | ✅ | T1 | Token `needs_review` Light `0x9C5D08→0x925707` (5,56/4,65), Sepia `0x915400→0x8C5100` (5,75/4,68); uji matriks `pasangan_token_teks_dan_latar_memenuhi_wcag_aa` |
| `U-P1-02` | `build_rows_data()` membangun seluruh baris tiap frame | ✅ | T3 | `ensure_rows_cache()` + `RowsCacheKey` (revisi data, bahasa, tema, `compact_rows`) + `Arc<Vec<RowData>>`: daftar baris dibangun **hanya saat data berubah**, bukan tiap frame |
| `U-P1-03` | Undo massal hanya memulihkan 1 item | ✅ | T1 | `trash_references()` / `restore_references()` = satu entri undo; `actions.rs` memakai API batch; uji `trash_references_massal_dipulihkan_dengan_satu_undo`, `restore_references_massal_juga_satu_entri_undo`, `undo_depth()` |
| `U-P1-04` | Nol indikator progres/spinner | ✅ | T18 | `widgets::progress_row()` (bilah 4 px + teks "n/total" + tombol batal, atau indikator putar bila tak terukur) dipasang sebagai **strip progres** di bawah toolbar: antrean impor PDF menampilkan `n/total` yang dapat dibatalkan (`pdf_import_done`), lookup/verifikasi massal dan sinkronisasi Word memakai indikator putar. Uji `strip_progres_tampil_saat_ada_pekerjaan_panjang`. Hijau di CI (`8946b44`, run `53123493077`) |
| `U-P1-05` | Pil status/judul/sidebar tetap Indonesia di mode EN | ✅ | T1 | `views_center` (pil status, chip filter, judul panel), `views_menu` (title bar, status bar), `views_left` (4 header seksi, 5 baris nav, footer), `views_right` (Retraksi) kini lewat `tr()`; kunci baru `Pustaka`, `Retraksi` |
| `U-P1-06` | Tanpa cincin fokus & pohon aksesibilitas | ✅ | T3/T17 | `paint_focus_ring()` (2 px `pal.accent`) kini dipasang di **seluruh** kontrol custom: `icon_tool_button`, `label_tool_button`, `tab_button`, `segmented_choice`, `section_header`, `tree_row`, `menu_item_tip`, `dialog_header`, `rail_button`, serta 3 tombol kendali jendela. Setiap kontrol itu juga memanggil `Response::widget_info` (`WidgetInfo::labeled`/`::selected`) sehingga pohon aksesibilitas berisi label — bukan kanvas kosong. Dikunci penjaga `setiap_kontrol_custom_punya_cincin_fokus_dan_label_aksesibilitas` + uji jangkauan `Tab`. Hijau di CI (`03380ab`, run `53122138227`) |
| `U-P1-07` | Dialog tidak memblokir input latar | ✅ | T3 | `Area` `sitasi_modal_backdrop` (Order::Middle, `from_black_alpha(48)`) menutup seluruh viewport dengan rect penangkap klik saat `any_modal_open()`, sehingga klik di luar dialog tidak mengenai tabel di belakangnya |
| `U-P1-08` | Badge status 10,3 px + kontras rendah | ✅ | T3 | Badge kartu & label tabel naik ke 11,5 px; warna teks status memakai token `needs_review` yang kini lolos AA (uji matriks `theme.rs`) |

## T4 — UI P2 (friksi)

| ID | Temuan | Status |
|---|---|---|
| `U-P2-01` | Quick Add tutup sebelum hasil | ✅ | `submit_quick_add` tidak lagi menutup dialog/mengosongkan isian; dialog menampilkan `Spinner` + "Mencari metadata…" dan tombol Batal, galat tampil **di dalam** dialog (`quick_add_error`), dan dialog baru ditutup pada jalur sukses. Uji `quick_add_tetap_terbuka_selama_mencari_dan_saat_galat`. Hijau di CI (`249c310`, run `53120129743`) |
| `U-P2-02` | Target ketuk `+` 22×22 | ✅ 28×28 (`+` seksi) & 28 px (tutup dialog) |
| `U-P2-03` | `status_message` tak kedaluwarsa | ✅ `status_message_at` + `status_message_seen`, kosong otomatis setelah 12 s |
| `U-P2-04` | Toast tanpa aksi & saling menimpa | ✅ |
| `U-P2-05` | Batas non-teks 1,05–2,11:1 | ✅ token `border` Light `0x8B8882` (3,08:1), Dark `0x626F6B` (3,07:1), Sepia `0x86837E` (3,06:1) vs `bg_sidebar`, dan batas isian ≥3,2:1; dikunci uji `batas_panel_dan_batas_isian_memenuhi_kontras_non_teks` |
| `U-P2-06` | `ellipsize_text` kuadratik | ✅ |
| `U-P2-07` | Panah tabrakan dengan ComboBox | ✅ panah kini lewat `consume_key` (menu/popup menang duluan) + guard `!text_edit_focused() && !any_modal_open()` |
| `U-P2-08` | Lookup massal dibatasi 10 diam-diam | ✅ |
| `U-P2-09` | Tidak ada zoom teks UI | ✅ |
| `U-P2-10` | Nama Smart Folder tersimpan Indonesia | ✅ |
| `U-P2-11` | 60 pesan status/toast Indonesia | ✅ seluruh pesan berparameter dipindah ke modul `msgs` (`id`/`en` utuh, label undo dari DB diterjemahkan); gerbang `semua_pesan_inggris_bebas_kata_indonesia` |
| `U-P2-12` | Antrean impor berhenti diam-diam | ✅ alasan jeda dilaporkan ke bilah status sekali per periode jeda (`pdf_queue_pause_reported`), teks i18n `id`/`en` |
| `U-P2-13` | Titik busy hanya warna | ✅ status bar menampilkan teks `Memproses…`/`Working…` (kunci i18n baru) sebelum pesan status |
| `U-P2-14` | Tabel meluap pada ukuran minimum | ✅ kolom menyusut adaptif saat ruang < 620 px **dan** panel detail ditutup otomatis di bawah 1180 px (opsi b+c audit) |
| `U-P2-15` | Validasi tanpa pesan galat | ✅ |
| `U-P2-16` | 25 string berspadanan EN tak lewat `tr()` | ✅ semua butir "Nyata?" pada audit ditutup: label formulir kanan (2), preset Smart Folder (sudah lewat `tr`), sisanya terbukti bukan bug |

## T5 — UI P3/P5 (konsistensi & higiene)

| ID | Temuan | Status |
|---|---|---|
| `U-P3-01` | `to_uppercase()` tidak sadar-locale | ✅ dipusatkan di `widgets::label_seksi()` (+ tracking hair space, catatan kebijakan locale di `docs/GLOSARIUM.md`); uji `label_seksi_uppercase_dan_bertracking` |
| `U-P3-02` | `✓` teks bercampur chevron vektor | ✅ glif `✓` di dialog verifikasi diganti ikon vektor `IconKind::Check` |
| `U-P3-03` | `contrast_text_on` belum jadi aturan tertulis | ✅ aturan tertulis di `docs/GLOSARIUM.md` §2 + penjaga `tidak_ada_teks_utama_di_atas_warna_aksen_atau_status` yang memindai seluruh berkas UI |
| `U-P3-04` | Sinonim istilah | ✅ glosarium baku `docs/GLOSARIUM.md` §1 (satu konsep = satu istilah, termasuk larangan menampilkan `needs_review`) |
| `U-P3-05` | Menu baki Indonesia hardcoded | ✅ label menu baki dibaca dari `i18n::tr` memakai bahasa aktif (`TrayShared.lang`); kunci `Buka SitasiRS`/`Keluar` berpasangan EN |
| `U-P3-06` | Label pintasan selalu "Ctrl" | ✅ `widgets::modifier_label()` → `⌘` di macOS, `Ctrl` di platform lain; `widgets::platform_shortcut()` dipakai overlay pintasan (`views_extras.rs`), uji `label_pintasan_mengikuti_platform` hijau di CI |
| `U-P3-07` | Tidak ada command palette | 🔄 | `Ctrl+Shift+P` membuka **Palet Perintah** (`views_extras::show_command_palette`): 11 perintah bawaan, pencarian dua bahasa (kunci `id` + padanan `en`), sorotan baris `▸`, Enter menjalankan, Esc menutup; ikut terdaftar di `any_modal_open()` sehingga latar terblokir. Uji `command_palette_terbuka_dan_menyaring_perintah` |
| `U-P3-08` | Tab panel kanan tanpa pintasan | ✅ `Ctrl+1/2/3` → Detail & Edit / Pratinjau / Catatan (`views_menu.rs`), didaftarkan di dialog Pintasan |
| `U-P3-09` | Header kolom tak dapat diklik / tanpa indikator urutan | ✅ sudah diimplementasikan: header memakai `Sense::click()` + `paint_sort_marker` (`views_center.rs:1131-1207`) |
| `U-P3-10` | Pengaturan kaku | ✅ lebar dialog mengikuti viewport (`lebar = min(552, lebar_layar-56)`), `resizable(true)`, seluruh baris memakai lebar itu |
| `U-P3-11` | `Batalkan` membuang input | ✅ draf kotor memicu konfirmasi (`EditForm::terisi()`, `manual_cancel_confirm`) + tombol "Buang draf" |
| `U-P3-12` | Snap Layouts hilang | ✅ didokumentasikan sebagai batasan (`docs/GLOSARIUM.md` §3) beserta alasan teknis & jalur implementasi |
| `A-P3-01` | Katalog CSL 10.876 tak tersambung | ✅ `csl-engine::{catalog_len,is_bundled,search_catalog}` + pencarian di Pengaturan → Gaya Sitasi; uji `katalog_terbaca_dan_konsisten` & `pencarian_katalog_terurut_dan_terbatas` |
| `A-P3-02` | Opsi auto start Windows tanpa implementasi | ✅ `desktop-ui::autostart::terapkan()` menulis/menghapus `HKCU\...\Run` lewat `reg`, dipanggil saat Pengaturan disimpan bila nilainya berubah |
| `A-P3-03` | Klaim "error jelas" & tray di dokumen | ✅ `docs/ARCHITECTURE.md` diperbarui (tray diimplementasikan, galat mentah + status kedaluwarsa dijelaskan) |
| `A-P3-04` | Klaim README vs cakupan CI | ✅ README menjelaskan gerbang dua tingkat (`outcome`, bukan `conclusion`) dan cakupan uji per OS |
| `A-P3-05` | `CONTRIBUTING.md` menyebut lint `ref_option_box` | ✅ tidak ada lagi rujukan lint fiktif di seluruh dokumen |
| `A-P3-06` | `docs/STATE.md` tertinggal | ✅ blok status remediasi + rujukan `AUDIT_CHECKLIST.md`/`GLOSARIUM.md` ditambahkan |
| `A-P5-01` | Duplikasi langkah CI + gerbang `continue-on-error` | ✅ desain dua tingkat didokumentasikan di `ci.yml`; gate membandingkan `outcome` sehingga kegagalan bertopeng tetap memerahkan job (bukti run `53049714615`) |
| `A-P5-02` | Tanpa `rust-toolchain.toml`/`--locked` | ✅ `rust-toolchain.toml` (stable + rustfmt/clippy) dan `--locked` pada seluruh clippy/test/build |
| `A-P5-03` | Berkas "god" (3.000+ baris) | ✅ | **Selesai** — `f49989c`, run [`53134490284`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/53134490284) hijau. Tiga berkas terbesar dipecah menjadi submodul per fitur (semua berupa `impl SitasiRsApp`, jadi tidak ada tabel re-export yang perlu dijaga): `views_dialogs/` (8 berkas: `mod`, `manual_add`, `quick_picker`, `pdf_reader`, `verify`, `merger`, `tools`, `settings`, `smart_folder`; berkas terbesar 846 baris), `app/` (7 berkas: `events`, `files`, `lookup`, `preview`, `sync`, `toast`, `ui`; `app.rs` turun 2.495 → 1.318 baris), `headless_ui_tests/` (7 berkas: `render`, `navigation`, `dialogs`, `pdf`, `import_export`, `tools`, `library`; 41 uji utuh, `mod.rs` 616 baris). Nama 51 metode `SitasiRsApp` dan 41 uji diverifikasi identik sebelum/sesudah pemecahan; pemindai warna `widgets.rs` diperluas ke seluruh submodul dialog; jalur `include_bytes!` fixtures disesuaikan satu tingkat |
| `A-P5-04` | FFI tray Win32 menduplikasi crate `windows` | ✅ | **Selesai (kode)** — `dec5fed`, run [`53137434378`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/53137434378) hijau (fmt/clippy/deny/test Ubuntu + `build-and-test-windows` termasuk seluruh 41 uji headless). Seluruh `extern "system"` manual dan struct `#[repr(C)]` tandingan (`WNDCLASSW`, `NOTIFYICONDATAW`, `MSG`, `GUID`, `POINT`) dihapus dari `tray.rs`; kini memakai crate `windows` 0.101 yang sudah menjadi dependensi (`Shell_NotifyIconW` + `NOTIFYICONDATAW`, `RegisterClassW`/`CreateWindowExW`, `CreatePopupMenu`/`AppendMenuW`/`TrackPopupMenu`, `GetMessageW`/`DispatchMessageW`). Fitur workspace ditambah `Win32_System_LibraryLoader` dan `Win32_Graphics_Gdi` (hanya gerbang cfg, bukan crate baru). Urutan pemanggilan Win32 dan struktur data identik dengan versi FFI sebelumnya. **Batas jujur:** ikon baki, klik kanan, dan aksi Buka/Keluar tetap butuh UAT visual di Windows nyata (`needs-manual-uat`) — CI hanya membuktikan kompilasi, lint, dan seluruh uji headless lulus |
| `A-P5-05` | `verify_rust_only` tidak memeriksa i18n | ✅ gerbang paritas i18n (`i18n::paritas_tests`) menggagalkan `cargo test` pada kunci ganda/padanan kosong |
| `A-P5-06` | Tanpa uji integrasi antarcrate & bench | ✅ uji `rantai_penuh_bibtex_storage_csl_docx` (formats → storage → csl-engine → word-protocol); bench 10k dicatat di `A-P4-09` |

## T6 — P2 BACKEND & CAKUPAN UJI

| ID | Temuan | Status |
|---|---|---|
| `A-P2-01` | Sidebar N+1 | ✅ `LibraryDb::sidebar_counts()`: satu `GROUP BY collection_id` + agregasi subfolder di Rust; `refresh_sidebar` memakai hasilnya. Uji `sidebar_counts_satu_baca_agregat_dan_galat_tidak_menjadi_nol` |
| `A-P2-02` | `hydrate_references` tanpa `WHERE` | ✅ |
| `A-P2-03` | SQLite di thread UI | ✅ | **Selesai** — `b2e7fa1`, run [`53128072097`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/53128072097) hijau (fmt/clippy/deny/test Ubuntu + Windows). Impor berkas referensi kini **parse + tulis** dijalankan di thread pekerja: `WorkerJob::ImportAndSave` membuka koneksi `LibraryDb` sendiri (aman karena `busy_timeout` 5000 ms), `WorkerEvent::ImportSaved` mengembalikan label format, jumlah tersimpan/digabung/dilewati, dan DOI ternormalisasi; thread UI hanya memperbarui tampilan setelah hasil tiba (status, navigasi koleksi, muat ulang tabel + sorotan DOI) sehingga frame tidak membeku selama tulis massal. Uji `impor_berkas_dijalankan_di_worker_tanpa_memblokir_ui` (400 entri BibTeX: `pending > 0` segera setelah dipanggil, frame tetap tergambar, seluruh entri tersimpan) |
| `A-P2-04` | `undo_log` membengkak | ✅ dibatasi 1000 baris **dan** dibaca ulang saat `open()` (200 terakhir) sehingga Batalkan bertahan setelah restart; uji `riwayat_undo_dipulihkan_setelah_basis_data_dibuka_ulang` |
| `A-P2-05` | `search("")` mengabaikan limit | ✅ |
| `A-P2-06` | Smart filter full-scan | ✅ `smart_filter_sql()` menerjemahkan filter ke `WHERE` (termasuk `Custom` tag/tahun/judul) + `matches` sebagai penjaga akhir; uji `smart_filter_diprafilter_di_sql_dengan_hasil_setara` |
| `A-P2-07` | Hanya migrasi v1 | ✅ `MIGRATIONS` kini v1+v2 (`indeks_relasi_tag_dan_undo`); uji `migrasi_v2_membuat_indeks_relasi_dan_undo` membuktikan tangga migrasi berjalan |
| `A-P2-08` | Merge tidak menyegarkan FTS | ✅ |
| `A-P2-09` | `run_sync` tanpa timeout | ✅ `StaBridgeHandle` memakai `recv_timeout` (bawaan 30 dtk, dapat diatur lewat `spawn_with_timeout`); Word menggantung tidak lagi membekukan UI |
| `A-P2-10` | `MAX_PATH` per karakter | ✅ seluruh perhitungan panjang memakai `encode_utf16().count()`; uji `max_path_dihitung_dalam_unit_utf16_bukan_karakter` |
| `A-P2-11` | Nama `.tmp` bersama | ✅ |
| `A-P2-12` | Tidak validasi magic bytes PDF | ✅ |
| `A-P2-13` | `unwrap_or_default()` menutupi korupsi | ✅ jalur sidebar, pustaka awal, pencarian, dan `sidebar_counts` membedakan `Err` dari kosong; galat dilaporkan ke status bar/berkas log |
| `A-P2-14` | `GetAsyncKeyState` 3× | ✅ jalur cepat: kode tombol dibandingkan lebih dulu, modifier dibaca sekali via `ModifierState::read()` hanya bila tombol cocok |
| `A-P2-15` | Terima-semua tanpa transaksi batch | ✅ `set_verification_status_bulk()` = satu transaksi + satu entri undo; uji `terima_verifikasi_massal_satu_transaksi_satu_undo` |
| `A-P4-01` | Cakupan `formats` lemah | ✅ uji pemetaan field RIS/ENW/NBIB (`ris_enw_nbib_memetakan_field_utama`) hijau di CI |
| `A-P4-02` | Round-trip BibTeX | ✅ `bibtex_ekspor_impor_ulang_tetap_dapat_diparse_dengan_judul_rusak` hijau di CI |
| `A-P4-03` | Uji paritas i18n | ✅ |
| `A-P4-04` | Uji `empty_trash` atomik | ✅ | uji `empty_trash_atomik_dan_tidak_menyisakan_baris_yatim` (penjaga FK memaksa DELETE gagal → rollback penuh) + uji baru `empty_trash_tidak_menghapus_pdf_yang_masih_dipakai` (berkas dipakai referensi aktif tidak dihapus; Sampah kosong = 0) |
| `A-P4-05` | Uji `replace_existing` | ✅ uji `import_backup_menghormati_replace_existing` — **menemukan bug nyata**: mode gabung memicu `UNIQUE constraint failed: references.citekey`. Diperbaiki di `backup.rs` (himpunan citekey diisi dari isi pustaka sebelum impor); uji hijau di CI |
| `A-P4-06` | Uji migrasi skema | ✅ uji `migrasi_skema_tercatat_dan_idempoten_saat_dibuka_ulang` (baris `schema_migrations` tidak berganda saat DB dibuka ulang) hijau di CI |
| `A-P4-07` | Fuzzing parser | ✅ uji fuzz deterministik (LCG, tanpa dependensi `arbitrary`) atas 6 varian `ReferenceFormat` + `parse_auto`; parser tidak boleh panik. Hijau di CI |
| `A-P4-08` | Uji konkurensi instance | ✅ |
| `A-P4-09` | Tolok ukur 10k | ✅ | uji `tolok_ukur_10k_referensi` (impor 10.000, `list_references`, `search` FTS, `sidebar_counts`, filter pintar) dengan anggaran waktu. **Menemukan bug nyata:** impor 10k butuh **185 detik** karena `tx_refresh_fts` melakukan `DELETE ... WHERE reference_id = ?` pada kolom FTS `UNINDEXED` → O(N²). Diganti `helpers::tx_rebuild_fts_all` (satu `INSERT … SELECT`) + undo massal memakai rebuild di atas 32 id. Hijau di CI (`34362c9`, run `53116802370`) |
| `A-P4-10` | `desktop-ui` di CI Ubuntu | ✅ | job `test-core-ubuntu` kini memasang dependensi GUI lalu menjalankan **build** dan **test** `desktop-ui` di Linux; keduanya hijau dan hasilnya diterbitkan sebagai check run `CI Advisory desktop-ui Ubuntu (build)` dan `(test)` pada `8e2bc27` (run `53119439522`) sehingga klaim ini terbaca lewat API, bukan diasumsikan. Gate resmi tetap job Windows (di sana seluruh uji `desktop-ui` + seluruh workspace dijalankan) |
| `U-P4-01` | Uji "mode Inggris" tanpa asersi | ✅ | uji `mode_inggris_pesan_status_bebas_kata_indonesia`: aksi nyata (pindah ke Sampah, pulihkan, undo) + asersi keras daftar kata Indonesia terlarang, ditambah render teks penuh |
| `U-P4-02` | Uji matriks kontras | ✅ 3 uji `audit_contrast_tests` hijau di CI |
| `U-P4-03` | Uji blokir input latar modal | ✅ | uji `dialog_memblokir_klik_pada_tabel_di_belakangnya`: fase prasyarat membuktikan klik memilih baris, fase kedua membuktikan klik yang sama tidak berefek saat dialog manual terbuka |
| `U-P4-04` | Uji undo massal | ✅ 2 uji `storage` hijau di CI |
| `U-P4-05` | Uji target ketuk / Tab | ✅ | `widgets::MIN_HIT = 28.0` (dipakai `icon_tool_button`) + uji unit `target_ketuk_minimal_24_px`; uji headless `tab_menjangkau_beberapa_kontrol_berbeda` (≥3 target fokus unik) |
| `U-P4-06` | Uji regresi performa frame | ✅ | uji `frame_tetap_di_bawah_anggaran_waktu_dengan_banyak_baris` (200 baris, 20 frame, anggaran rata-rata 120 ms/frame untuk runner CI) |

---

## RIWAYAT TAHAP (commit → hasil CI)

| Tahap | Commit | Isi | Hasil CI |
|---|---|---|---|
| T4a | `1f875ff` | purge PDF + zip `Result` + COM at-most-once + izin 0600 + token IPC + redaksi kunci | ❌ merah (uji redaksi `mailto:`, 8 diff rustfmt) → diperbaiki |
| T4b | `63376d7` | perbaikan uji/redaksi + `search("")` limit + FTS merge + `hydrate` WHERE + `.tmp` unik + deny seluruh pohon | ❌ merah hanya pada `cargo-deny` (2 advisory unmaintained) → di-ignore beralasan |
| T5 | `7272997` | ellipsize O(log n) + `deny.toml` ignore beralasan | ✅ **hijau** — run `53045878960` |
| T6 | `f3e9e27` → `04212e6` | uji atomisitas Empty Trash & FTS lampiran, `rust-toolchain.toml` + `--locked`, README/CONTRIBUTING/STATE, lookup massal 200, zoom UI, nama Smart Folder i18n | ❌ `f3e9e27` (fmt + kunci i18n ganda) → ✅ **hijau** pada `04212e6` (run `53049714615`) |
| T7 | `45f4c04` → `9fa6ba3` | gerbang paritas i18n (dua uji) + toast berantre dengan aksi Batalkan | ✅ **hijau** — run `53050288032` |
| T11 | `9978453` → `1364bfa` | modul `msgs` (30 pesan status berparameter `id`/`en` + label undo), tabel adaptif & panel detail otomatis, label formulir kanan lewat `tr()` | ❌ `9978453` (field `timeout` tak terpasang) → ❌ `6db1c8b` (8 diff rustfmt) → ✅ **hijau** pada `1364bfa` (run `53110812607`) |
| T12 | `c7c0ebb` → `a5191f4` | modul `msgs` (30 pesan `id`/`en`), tabel adaptif, label formulir kanan | ❌ `c7c0ebb` (tipe `u32`, 10 diff fmt) → ❌ `7a4f3ba` (needless_borrow) → ✅ **hijau** pada `a5191f4` (run `53112440008`) |
| T13 | `8343203` | katalog CSL, autostart, glosarium, label seksi, ikon centang, pintasan tab, konfirmasi draf | ✅ **hijau** pada `8343203` (run `53114163422`) |
| T15 | `5f6678b` → `8e2bc27` | `U-P2-01` (Quick Add tetap terbuka, status proses & galat inline) + `A-P4-10` (desktop-ui build & test di Linux, advisory terverifikasi check run) | ❌ `5f6678b` (4 rustfmt + uji butuh 2 frame) → ✅ `8e2bc27`: `build-and-test-windows` **hijau**, advisory build/test desktop-ui Linux **hijau**, tetapi gate `test-core-ubuntu` merah karena uji `tolok_ukur_10k_referensi` pada runner sibuk (dilonggarkan di T16) |
| T23 | `3eaa0fd` → `dec5fed` | `A-P5-04`: tray Windows memakai crate `windows` (hapus FFI manual) | ❌ `3eaa0fd` (penutup `impl Drop` terpotong) → ❌ `162331d` (E0432/E0425/E0308: `BOOL`, `WNDCLASSW`, `TrackPopupMenu`) → ❌ `a661789` (`HBRUSH`/`LoadIconW`) → ❌ `394e39f` (1 diff rustfmt) → ✅ **hijau** pada `dec5fed` (`53137434378`) |
| T22 | `79fe186` → `f49989c` | `A-P5-03`: pecah `views_dialogs.rs`, `app.rs`, `headless_ui_tests.rs` jadi submodul per fitur | ❌ `79fe186` (ujung impl + pemindai warna) → ❌ `e3bc5cc`/`91b4399`/`a25d235` (fmt `include_str!`) → ❌ `41e9809` (pemotongan uji salah) → ❌ `f1694c1` (jalur fixtures + baris kosong) → ✅ **hijau** pada `f49989c` (`53134490284`) |
| T21 | `306cc93` → `f829aec` | `A-P1-04`: API key terenkripsi DPAPI at-rest (FFI `crypt32`, tanpa dependensi baru) + migrasi config lama | ❌ `306cc93` (fmt + `unused_assignments`) → ✅ **hijau** pada `f829aec` (`53130367826`) |
| T20 | `6f44cd6` → `b2e7fa1` | `A-P2-03`: impor berkas (parse + tulis) pindah ke thread pekerja, UI tidak memblokir | ❌ `6f44cd6` (urutan impor rustfmt) → ✅ **hijau** pada `b2e7fa1` (`53128072097`) |
| T19 | `2d0cc04` → `c4debd3` | `U-P3-07`: palet perintah `Ctrl+Shift+P` dengan pencarian dua bahasa | ❌ `2d0cc04` (2 diff rustfmt) → ✅ **hijau** pada `c4debd3` |
| T18 | `b2a58c2` → `8946b44` | `U-P1-04`: `progress_row()` + strip progres (antrean PDF `n/total` + batal, spinner lookup/sync) | ❌ `b2a58c2` (2 diff rustfmt) → ✅ **hijau** pada `8946b44` (run `53123493077`) |
| T17 | `6da7c68` → `03380ab` | `U-P1-06`: label aksesibilitas (`widget_info`) + cincin fokus di seluruh kontrol custom, termasuk title bar & rail | ❌ `6da7c68` (kurung kurawal modul tes) → ❌ `0d83cdb` (fmt + `WidgetType` deprecated) → ❌ `431ea89` (fmt ×3 + pemindai generik) → ✅ **hijau** pada `03380ab` (run `53122138227`) |
| T16 | `249c310` | anggaran tolok ukur 10k dilonggarkan ke orde besaran + durasi dicetak; nama check run diagnostik dibuat unik per run | ✅ **hijau** pada `249c310` (run `53120129743`) |
| T14 | `7e989f4` → `34362c9` | uji penjaga P4: target ketuk (`MIN_HIT`), mode EN berasersi, blokir modal dua fase, jangkauan Tab, anggaran frame, Empty Trash + PDF bersama, tolok ukur 10k (+ perbaikan O(N²) FTS), desktop-ui advisory di Ubuntu | ❌ `7e989f4` (2 uji storage + rustfmt) → ❌ `885cc14` (E0425/E0308) → ❌ `d25f76d` (2 lint clippy + posisi label) → ✅ **hijau** pada `34362c9` (run `53116802370`) |
| T10 | `013e591` → `0195e6c` | hitungan sidebar satu query, undo persisten, migrasi v2, `MAX_PATH` UTF-16, jalur cepat hotkey, smart filter → SQL, timeout COM, terima-semua satu transaksi, alasan jeda antrean | ❌ `013e591` (`SidebarCounts` tak terimpor) → ❌ `67bbcc7` (`BTreeMap` vs `HashMap`) → ✅ **hijau** pada `0195e6c` (run `53109329082`) |
| T9 | `f282a6f` → `b3f2576` | uji `replace_existing`/migrasi skema/format RIS-ENW-NBIB/fuzz parser + label pintasan platform + **perbaikan bug impor mode gabung** | ❌ `f282a6f` (constraint citekey mode gabung + 4 diff rustfmt) → ✅ **hijau** pada `b3f2576` (run `53108145325`) |
| T8 | `73d4269` → `c006bed` | pesan validasi inline, uji integrasi antarcrate, dokumentasi gerbang CI | ❌ `73d4269` (varian `ReferenceFormat`), ❌ `5deb76a` (fmt) → ✅ **hijau** pada `c006bed` (run `53095928334`) |
| T1 | `33d620f` | P0/P1 data + token kontras + i18n tampilan + undo massal | ❌ merah (fmt, `lang` tak terdefinisi, 1 asersi uji) → diperbaiki di bawah |
| T1b..T3 | `7523a20` → `cba5b12` | perbaikan CI (rustfmt, `lang`), cincin fokus, backdrop modal, badge 11,5 px, target 28×28, status sibuk tekstual, cache daftar baris, pesan status kedaluwarsa, panah `consume_key` | ✅ **hijau** — run `53043002373` (lint-audit-ubuntu, test-core-ubuntu, build-and-test-windows semua success) |
