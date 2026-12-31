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
| ✅ Selesai (CI hijau) | 0 | 0 | 0 | 0 | 0 | 0 | **0** |
| 🔄 Dikerjakan (menunggu CI) | 4 | 5 | 0 | 1 | 3 | 0 | **13** |
| ⬜ Belum | 3 | 8 | 31 | 17 | 13 | 6 | **78** |

> Angka di tabel ini **wajib** diperbarui setiap akhir tahap. Sumber kebenaran adalah tabel per-temuan di bawah.

---

## T0 — INFRASTRUKTUR VERIFIKASI (prasyarat semua tahap)

| # | Item | Status | Bukti |
|---|---|---|---|
| T0-1 | Repo memakai CI GitHub sebagai satu-satunya build/test (tanpa build lokal) | ✅ | `.github/workflows/ci.yml`: job `lint-audit-ubuntu` (fmt, verify_rust_only, cargo-deny, clippy `-D warnings`) + `test-core-ubuntu` + `build-and-test-windows` (`cargo test --workspace`, release build, smoke headless, paket portable) |
| T0-2 | Uji regresi ditempatkan di suite yang dijalankan CI (bukan skrip terpisah) | ✅ | Uji baru ditaruh di `crates/*/src/tests.rs` dan modul `#[cfg(test)]` di `theme.rs`, ikut `cargo test --workspace` |
| T0-3 | Setiap temuan punya uji yang **gagal pada kode lama** dan **lulus pada kode baru** | 🔄 | Lihat kolom Bukti tiap temuan |
| T0-4 | Node audit aksesibilitas & i18n berbasis pemindaian sumber (gate) | ⬜ | Rencana: `i18n` gate test di `i18n.rs` (T3) |
| T0-5 | Tolok ukur performa 1k/10k referensi | ⬜ | Rencana: uji `benches/` atau uji `#[ignore]` + job opsional (T4) |

---

## T1 — DATA KRITIS (P0) · target: tidak ada kehilangan data

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `A-P0-01` | Escape field BibTeX tidak lengkap (`bibtex.rs:1058`) | 🔄 | T1 | `format_bibtex_field_value` kini membuang kurung tak seimbang + karakter kendali; uji `bibtex_field_value_selalu_seimbang_dan_bebas_karakter_kendali` & `bibtex_ekspor_impor_ulang_tetap_dapat_diparse_dengan_judul_rusak` (sekaligus menutup `A-P4-02`) |
| `A-P0-02` | `empty_trash()` tidak atomik (`crud.rs:870`) | 🔄 | T1 | Seluruh perubahan DB dalam **satu transaksi**; berkas dihapus setelah commit. Uji `empty_trash` atomik: **belum ditulis** (lihat `A-P4-04`) |
| `A-P0-03` | Hapus permanen meninggalkan PDF yatim (`crud.rs:286`) | ⬜ | T1b | Rencana: `purge_reference()` mengembalikan `Vec<PathBuf>`; UI menghapus berkas setelah commit |
| `A-P0-04` | `remove_attachment` tidak menyegarkan FTS (`import_pdf.rs:238`) | 🔄 | T1 | `remove_attachment` kini mengambil `reference_id`, menghapus lampiran, lalu `tx_refresh_fts` dalam satu transaksi. Uji khusus: **belum** (menyusul di T1b) |
| `A-P0-05` | `write_clean_docx` menelan galat zip (`ooxml.rs:509`) | ⬜ | T1b | Rencana: ubah ke `Result<Vec<u8>, WordPortError>` + propagasi |
| `A-P0-06` | Retry COM tidak idempoten (`lib.rs:167`) | ⬜ | T2b | Rencana: pisahkan retry koneksi vs mutasi; `WordDocumentPort` menandai operasi non-idempoten |
| `A-P0-07` | `xml_escape` melewatkan karakter kendali XML (`rich.rs`) | 🔄 | T1 | `is_xml10_legal_char` + uji `xml_escape_membuang_karakter_kendali_ilegal_xml10` |

## T2 — KEAMANAN & INTEGRITAS (P1 non-UI)

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `A-P1-01` | Salinan DB migrasi terbaca semua pengguna (`migrate.rs:61`) | ⬜ | T2 | Rencana: `0o700/0o600` di Unix, ACL khusus di Windows |
| `A-P1-02` | IPC single-instance tanpa autentikasi (`single_instance.rs`) | ⬜ | T2 | Rencana: token handshake acak per sesi, wajib pada pesan |
| `A-P1-03` | `deny.toml` mematikan `unmaintained`/`unsound` | ⬜ | T2 | Rencana: `deny` + daftar `ignore` beralasan |
| `A-P1-04` | API key plaintext & redaksi sempit | ⬜ | T2 | Rencana: izin berkas `0600` + redaksi berbasis daftar kunci + uji log |
| `A-P1-05` | Hyperlink RTF tanpa escape backslash (`rich.rs:167`) | 🔄 | T1 | `is_safe_hyperlink_char` + uji `rtf_hyperlink_tidak_dapat_merusak_struktur_kontrol` |

## T3 — UI P1 (yang dirasakan pengguna)

| ID | Temuan | Status | Tahap | Bukti / tindakan |
|---|---|---|---|---|
| `U-P1-01` | Kontras teks status gagal AA di baris hover | 🔄 | T1 | Token `needs_review` Light `0x9C5D08→0x925707` (5,56/4,65), Sepia `0x915400→0x8C5100` (5,75/4,68); uji matriks `pasangan_token_teks_dan_latar_memenuhi_wcag_aa` |
| `U-P1-02` | `build_rows_data()` membangun seluruh baris tiap frame | ⬜ | T3 | Rencana: cache `RowData` + revisi data, tooltip lazy |
| `U-P1-03` | Undo massal hanya memulihkan 1 item | 🔄 | T1 | `trash_references()` / `restore_references()` = satu entri undo; `actions.rs` memakai API batch; uji `trash_references_massal_dipulihkan_dengan_satu_undo`, `restore_references_massal_juga_satu_entri_undo`, `undo_depth()` |
| `U-P1-04` | Nol indikator progres/spinner | ⬜ | T3 | Rencana: `progress_row()` + pasang pada impor PDF, lookup massal, sync Word, backup |
| `U-P1-05` | Pil status/judul/sidebar tetap Indonesia di mode EN | 🔄 | T1 | `views_center` (pil status, chip filter, judul panel), `views_menu` (title bar, status bar), `views_left` (4 header seksi, 5 baris nav, footer), `views_right` (Retraksi) kini lewat `tr()`; kunci baru `Pustaka`, `Retraksi` |
| `U-P1-06` | Tanpa cincin fokus & pohon aksesibilitas | ⬜ | T3 | Rencana: cincin fokus 2 px di 8 widget + `WidgetInfo::labeled` |
| `U-P1-07` | Dialog tidak memblokir input latar | ⬜ | T3 | Rencana: backdrop `Area` layar penuh saat `any_modal_open()` |
| `U-P1-08` | Badge status 10,3 px + kontras rendah | ⬜ | T3 | Rencana: 11,5 px + latar pil bertint |

## T4 — UI P2 (friksi)

| ID | Temuan | Status |
|---|---|---|
| `U-P2-01` | Quick Add tutup sebelum hasil | ⬜ |
| `U-P2-02` | Target ketuk `+` 22×22 | ⬜ |
| `U-P2-03` | `status_message` tak kedaluwarsa | ⬜ |
| `U-P2-04` | Toast tanpa aksi & saling menimpa | ⬜ |
| `U-P2-05` | Batas non-teks 1,05–2,11:1 | 🔄 (sebagian: token `border` Light `0xDEDAD0→0x928F89`, Dark `0x2E3432→0x5C6864`, Sepia `0xD8CEB8→0x928C7D`; batas isian ikut naik ke ≥3,2:1) |
| `U-P2-06` | `ellipsize_text` kuadratik | ⬜ |
| `U-P2-07` | Panah tabrakan dengan ComboBox | ⬜ |
| `U-P2-08` | Lookup massal dibatasi 10 diam-diam | ⬜ |
| `U-P2-09` | Tidak ada zoom teks UI | ⬜ |
| `U-P2-10` | Nama Smart Folder tersimpan Indonesia | ⬜ |
| `U-P2-11` | 60 pesan status/toast Indonesia | ⬜ |
| `U-P2-12` | Antrean impor macet saat modal verifikasi | ⬜ |
| `U-P2-13` | Titik busy hanya warna | ⬜ |
| `U-P2-14` | Tabel meluap pada ukuran minimum | ⬜ |
| `U-P2-15` | Validasi tanpa pesan galat | ⬜ |
| `U-P2-16` | 25 string berspadanan EN tak lewat `tr()` | 🔄 (tertutup bersama `U-P1-05`; sisa: `views_right` 1 baris, `views_dialogs` preset) |

## T5 — UI P3/P5 (konsistensi & higiene)

| ID | Temuan | Status |
|---|---|---|
| `U-P3-01` | `to_uppercase()` tidak sadar-locale | ⬜ |
| `U-P3-02` | `✓` teks bercampur chevron vektor | ⬜ |
| `U-P3-03` | `contrast_text_on` belum jadi aturan tertulis | ⬜ |
| `U-P3-04` | Sinonim istilah | ⬜ |
| `U-P3-05` | Menu baki Indonesia hardcoded | ⬜ |
| `U-P3-06` | Label pintasan selalu "Ctrl" | ⬜ |
| `U-P3-07` | Tidak ada command palette | ⬜ |
| `U-P3-08` | Tab panel kanan tanpa pintasan | ⬜ |
| `U-P3-09` | Header kolom tak dapat diklik / tanpa indikator urutan | ⬜ |
| `U-P3-10` | Pengaturan kaku | ⬜ |
| `U-P3-11` | `Batalkan` membuang input | ⬜ |
| `U-P3-12` | Snap Layouts hilang | ⬜ |
| `A-P3-01`..`A-P3-06` | Drift dokumentasi | ⬜ |
| `A-P5-01`..`A-P5-06` | Higiene CI/struktur | ⬜ |

## T6 — P2 BACKEND & CAKUPAN UJI

| ID | Temuan | Status |
|---|---|---|
| `A-P2-01` | Sidebar N+1 | ⬜ |
| `A-P2-02` | `hydrate_references` tanpa `WHERE` | ⬜ |
| `A-P2-03` | SQLite di thread UI | ⬜ |
| `A-P2-04` | `undo_log` membengkak | ⬜ |
| `A-P2-05` | `search("")` mengabaikan limit | ⬜ |
| `A-P2-06` | Smart filter full-scan | ⬜ |
| `A-P2-07` | Hanya migrasi v1 | ⬜ |
| `A-P2-08` | Merge tidak menyegarkan FTS | ⬜ |
| `A-P2-09` | `run_sync` tanpa timeout | ⬜ |
| `A-P2-10` | `MAX_PATH` per karakter | ⬜ |
| `A-P2-11` | Nama `.tmp` bersama | ⬜ |
| `A-P2-12` | Tidak validasi magic bytes PDF | ⬜ |
| `A-P2-13` | `unwrap_or_default()` menutupi korupsi | ⬜ |
| `A-P2-14` | `GetAsyncKeyState` 3× | ⬜ |
| `A-P2-15` | Terima-semua tanpa transaksi batch | ⬜ |
| `A-P4-01` | Cakupan `formats` lemah | ⬜ |
| `A-P4-02` | Round-trip BibTeX | 🔄 (uji baru di T1) |
| `A-P4-03` | Uji paritas i18n | ⬜ |
| `A-P4-04` | Uji `empty_trash` atomik | ⬜ |
| `A-P4-05` | Uji `replace_existing` | ⬜ |
| `A-P4-06` | Uji migrasi skema | ⬜ |
| `A-P4-07` | Fuzzing parser | ⬜ |
| `A-P4-08` | Uji konkurensi instance | ⬜ |
| `A-P4-09` | Tolok ukur 10k | ⬜ |
| `A-P4-10` | `desktop-ui` di CI Ubuntu | ⬜ |
| `U-P4-01` | Uji "mode Inggris" tanpa asersi | ⬜ |
| `U-P4-02` | Uji matriks kontras | 🔄 (3 uji baru di `theme.rs`) |
| `U-P4-03` | Uji blokir input latar modal | ⬜ |
| `U-P4-04` | Uji undo massal | 🔄 (2 uji baru di `storage`) |
| `U-P4-05` | Uji target ketuk / Tab | ⬜ |
| `U-P4-06` | Uji regresi performa frame | ⬜ |

---

## RIWAYAT TAHAP (commit → hasil CI)

| Tahap | Commit | Isi | Hasil CI |
|---|---|---|---|
| T1 | _(lihat `git log`)_ | P0 data + kontras + i18n tampilan + undo massal | 🔄 menunggu |
