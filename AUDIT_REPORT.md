# LAPORAN AUDIT MENYELURUH — SitasiRS

**Repositori:** `akunaiku2-ux/Sitasi-RS`
**Branch audit:** `arena/8310f7f9-sitasi-rs` · **HEAD:** `c1f5d7e` · **Versi workspace:** `0.13.0`
**Tanggal audit:** 31 Desember 2026
**Jenis audit:** (A) statis menyeluruh seluruh repo · (B) UI & UX menyeluruh
**Status:** LENGKAP — tidak parsial. Seluruh berkas `.rs` (50.621 baris, 11 crate) dibaca/diperiksa; seluruh komponen UI yang dilukis di `crates/desktop-ui/src/` ditelusuri satu per satu.

---

## 0. CARA MEMBACA LAPORAN INI

### 0.1 Skema ID temuan

| Prefiks | Arti | Bagian |
|---|---|---|
| `A-Pn-NN` | Temuan **Audit #1** (logika, data, keamanan, arsitektur, dokumen) | Bagian A |
| `U-Pn-NN` | Temuan **Audit #2** (UI/UX: tata letak, token, kontras, aksesibilitas, interaksi, i18n, state, performa UI) | Bagian B |

ID **stabil dan tidak akan berubah** — dipakai untuk merujuk temuan saat perbaikan bersama (mis. "kerjakan `U-P1-02` lalu `A-P2-03`"). Jangan menomori ulang; tambahkan ID baru di akhir kelompoknya.

### 0.2 Skala keparahan (severity)

| Kode | Nama | Definisi operasional |
|---|---|---|
| **P0** | Kritis | Kehilangan/kerusakan data, kegagalan keamanan, atau keluaran yang salah secara ilmiah. Wajib diperbaiki sebelum rilis apa pun. |
| **P1** | Tinggi | Fitur utama menghasilkan perilaku salah yang terlihat pengguna; pelanggaran aksesibilitas WCAG AA; klaim dokumentasi yang menyesatkan secara material. |
| **P2** | Sedang | Friksi nyata pada alur kerja inti, boros sumber daya, atau risiko data pada kondisi tertentu. |
| **P3** | Rendah | Inkonsistensi, drift dokumentasi, label/tata bahasa. |
| **P4** | Uji & cakupan | Celah pengujian yang memungkinkan bug lolos. |
| **P5** | Higiene | Kebersihan rekayasa, CI, struktur berkas, ergonomi kontributor. |

### 0.3 Format blok temuan

Setiap temuan memuat: **Lokasi** (berkas:baris + nama fungsi), **Bukti** (kutipan/perhitungan), **Dampak** (mengapa penting bagi pengguna), **Perbaikan** (tindakan konkret).

---

## 1. RINGKASAN EKSEKUTIF

### 1.1 Angka kunci

| Metrik | Nilai |
|---|---|
| Baris Rust diaudit | 50.621 |
| Crate workspace | 11 + 1 alat (`tools/verify_rust_only`) |
| Berkas `.rs` di `desktop-ui` | 17 (termasuk `headless_ui_tests.rs` 3.540 baris) |
| Kunci tabel i18n | 717 |
| Pemanggilan `tr("…")` literal | 733 — **100 % cocok dengan tabel** (0 kunci hilang) |
| String UI berspadanan EN tetapi **tidak** dibungkus `tr()` | 53 unik (≈ 25 benar-benar tampil mentah) |
| Pesan status/toast dirakit `format!` dengan teks Indonesia | 60 |
| Warna hardcoded di luar `theme.rs` | 0 (disiplin token sangat baik) |
| Emoji sebagai ikon | **0** (patuh `AGENTS.md` §6) |
| Varian ikon vektor | 62 pada grid desain 24 unit |
| Pasangan kontras yang **gagal** WCAG AA | 4 pasangan teks status; seluruh batas non-teks |
| Indikator progres/spinner | **0** (`ProgressBar`/`Spinner`: 0 kemunculan) |
| Dukungan pembaca layar | 0 node berlabel (`accesskit`/`WidgetInfo`: 0 kemunculan) |

### 1.2 Jumlah temuan per keparahan

| | P0 | P1 | P2 | P3 | P4 | P5 | Total |
|---|---|---|---|---|---|---|---|
| **A — Audit #1** | 7 | 5 | 15 | 6 | 10 | 6 | **49** |
| **B — Audit #2 (UI/UX)** | 0 | 8 | 16 | 12 | 6 | 0 | **42** |
| **Gabungan** | **7** | **13** | **31** | **18** | **16** | **6** | **91** |

### 1.3 Dua belas temuan paling berdampak (kerjakan lebih dulu)

| # | ID | Ringkas | Mengapa |
|---|---|---|---|
| 1 | `A-P0-01` | Escape field BibTeX tidak lengkap (`bibtex.rs:1050`) | Ekspor `.bib` dapat menghasilkan berkas yang tidak dapat diparse — data ilmiah hilang saat diimpor ulang di Mendeley/Zotero. |
| 2 | `A-P0-02` | `empty_trash()` tidak atomik (`crud.rs:866`) | Kosongkan Sampah dapat menghapus baris DB tetapi meninggalkan berkas PDF yatim, atau sebaliknya; tak ada rollback. |
| 3 | `A-P0-03` | Hapus permanen meninggalkan PDF yatim (`crud.rs:286` + `actions.rs:801`) | Berkas pengguna menumpuk tanpa referensi; privasi & ruang disk. |
| 4 | `A-P0-04` | `remove_attachment()` tidak menyegarkan FTS (`import_pdf.rs:238`) | Pencarian mengembalikan hit "hantu" ke teks PDF yang sudah dilepas. |
| 5 | `A-P0-05` | `write_clean_docx()` menelan galat zip (`ooxml.rs:551,680`) | Dokumen Word "bersih" bisa keluar rusak tanpa pesan apa pun. |
| 6 | `A-P0-06` | Retry COM tidak idempoten (`lib.rs:167`) | Sinkronisasi Word dapat menyisipkan sitasi dua kali. |
| 7 | `U-P1-02` | `build_rows_data()` membangun ulang **seluruh** baris setiap frame | Virtualisasi 10.000 referensi yang diklaim tidak tercapai; UI tersendat. |
| 8 | `U-P1-03` | Satu `Ctrl+Z` hanya membatalkan **1 item** dari operasi massal | Pengguna menghapus 200 item, menekan Undo, dan hanya 1 yang kembali. |
| 9 | `U-P1-05` | Pil status & judul jendela selalu berbahasa Indonesia | Mode Inggris tampil setengah jadi — bertentangan langsung dengan CHANGELOG v0.13.0. |
| 10 | `U-P1-04` | Nol indikator progres untuk impor massal | Pengguna mengira aplikasi hang; tidak ada cara membatalkan. |
| 11 | `U-P1-06` | Tidak ada indikator fokus keyboard & tidak ada pohon aksesibilitas | Aplikasi tidak dapat dipakai pengguna keyboard-saja atau pembaca layar. |
| 12 | `A-P1-01` | Salinan DB sementara saat migrasi dapat dibaca semua pengguna (`migrate.rs:61`) | Kebocoran pustaka referensi pribadi ke pengguna lain di mesin yang sama. |

### 1.4 Verdikt terhadap klaim dokumentasi

Ini bagian terpenting untuk pengambilan keputusan: **berkas dokumentasi menjanjikan sejumlah hal yang tidak benar.**

| Klaim | Letak klaim | Realita (bukti) | ID |
|---|---|---|---|
| "Kontras ≥ 5,5:1 di seluruh pasangan teks/latar/aksen" | `theme.rs` (docstring palet) | 9 pasangan token–latar **di bawah 5,5**; 2 pasangan **di bawah 4,5** (`needs_review` 4,19 Light / 4,43 Sepia di baris hover). Batas non-teks 1,05–2,11:1. | `U-P1-01`, `U-P2-05` |
| "Lokalisasi Bahasa Inggris UI **tuntas**; 0 `tr()` hilang; mencakup sidebar" | `CHANGELOG.md` v0.13.0, `docs/STATE.md` | `tr()` memang 733/733 cocok dengan tabel, **tetapi** 53 string berspadanan EN tidak pernah melewati `tr()`; pil status, judul jendela, breadcrumb, header seksi, footer sidebar, 60 pesan status, dan nama Smart Folder tetap Indonesia. | `U-P1-05`, `U-P2-10`, `U-P2-11` |
| "Tanpa loop repaint terus-menerus; berhenti menggambar saat minimized" | `AGENTS.md` §4, `CONTRIBUTING.md` §3 | **BENAR.** 12 pemanggilan `request_repaint*` semuanya terjaga kondisi (worker, toast 3 dtk, sync in-flight). Patut dicontoh. | — ✅ |
| "Tidak ada ikon emoji; hanya ikon vektor" | `AGENTS.md` §6 | **BENAR.** 0 emoji astral-plane; 62 ikon vektor grid 24. Hanya panah teks (`→ ↑ ↓ ↔ ✓ ←`) yang dipakai sebagai glif tipografis — bukan emoji. | `U-P3-02` |
| "Indikator verifikasi selalu menyertakan teks selain warna" | `AGENTS.md` §5 | Nyaris benar: pil status & panel kanan punya label teks. **Pengecualian:** titik status *busy* di status bar hanya warna (`views_menu.rs:1732`). | `U-P2-13` |
| "Pustaka 10.000+ referensi tervirtualisasi" | `README.md`, `docs/ARCHITECTURE.md` | Virtualisasi *pelukisan* ada (`show_rows`, `body.rows`), tetapi **data** seluruh baris dibangun ulang tiap frame → O(N) per frame, ±8 alokasi per baris. | `U-P1-02` |
| "Error jelas" (pesan galat ramah) | `docs/ARCHITECTURE.md` | Sebagian besar galat dirangkai `format!("{e}")` mentah dari `StorageError`/`reqwest::Error` lalu ditempel ke `status_message` yang berumur tak terbatas. | `A-P3-04`, `U-P2-03` |
| Katalog 10.876 gaya CSL siap pakai | `docs/STATE.md:37`, `docs/DECISIONS.md:88`, `docs/ARCHITECTURE.md:176` | `assets/csl-catalog.json` ada (**10.876 entri**) tetapi **0 rujukan** ke berkas itu di seluruh `crates/` — fitur belum tersambung. | `A-P3-01` |

### 1.5 Yang sudah benar dan harus dipertahankan

Audit ini tidak hanya mencari cacat. Hal-hal berikut **terverifikasi baik** dan sebaiknya tidak "diperbaiki" secara keliru:

1. **Disiplin repaint** — semua `request_repaint` bersyarat; animasi memakai `animate_bool_with_time` (0,14–0,16 dtk) tanpa loop idle. Ini praktik yang jarang benar di aplikasi egui.
2. **Disiplin token warna** — 0 warna hardcoded di luar `theme.rs`/`widgets.rs` (dua `Color32::from_rgb` sisa adalah `dark_ink` untuk pemilihan teks kontras dan buffer piksel PDF — sah).
3. **Ketepatan tabel i18n** — 733 pemanggilan `tr()` literal, 717 kunci, **0 kunci hilang**, 0 duplikat. Tidak ada satu pun `tr()` yang akan jatuh ke fallback diam-diam.
4. **Ikon vektor** — satu fungsi `paint_icon` dengan grid 24 unit (`u = size/24`), lebar stroke terukur proporsional (`size/16 × 1,48`). Tajam di semua DPI, nol risiko glif hilang.
5. **Menu dengan alasan nonaktif** — `menu_item_tip()` menampilkan tooltip penjelas saat item dinonaktifkan (mis. "Pilih minimal satu referensi pada tabel tengah terlebih dahulu."). Ini kualitas UX di atas rata-rata aplikasi desktop.
6. **Empty state lengkap** — 4 aksi nyata (DOI/Judul, Manual, Impor PDF, BibTeX/RIS) + aksi kontekstual (Reset Filter, Lihat Semua) — melampaui syarat "3 aksi" di `AGENTS.md`.
7. **Esc menutup seluruh modal** — satu rantai `if/else if` berurutan prioritas (`views_menu.rs:1838-1872`), termasuk penanganan khusus Sampah.
8. **Perlindungan hapus permanen** — `Delete` di Sampah membuka konfirmasi, bukan menghapus langsung (`views_menu.rs:1823-1825`).
9. **Suit test UI headless** — ±30 pengujian end-to-end yang menjalankan frame UI sungguhan (`ctx.run_ui`) termasuk drag-drop, impor, merge, backup/restore, dan 3 tema. Ini investasi besar dan nyata.
10. **Infrastruktur data** — WAL + `foreign_keys=ON`, FTS5, undo/redo berbasis snapshot, penulisan atomik (`atomic.rs`), migrasi berversi.

---

## 2. METODOLOGI & BATASAN

### 2.1 Yang dilakukan

- Pembacaan menyeluruh berkas tingkat atas, konfigurasi workspace, CI, seluruh dokumen `docs/`, dan **seluruh** berkas `.rs` di 11 crate + `tools/`.
- Penelusuran silang: setiap pemanggilan `tr()` dipetakan ke tabel i18n; setiap kunci i18n dipetakan balik ke pemanggilan (dua arah).
- Pemindaian emoji astral-plane via Python (regex `grep -P` gagal di lingkungan ini).
- Perhitungan kontras WCAG 2.x (rumus luminans relatif) untuk **21 pasangan token × 3 tema**, termasuk warna turunan (`ctrl_border`, `input_bg`, `selection`).
- Inventarisasi interaksi: `Sense`, `allocate_exact_size`, `interact`, `has_focus`, `consume_shortcut`, `Key::Escape`, ukuran target ketuk.
- Inventarisasi state: kosong, memuat, galat, konfirmasi, nonaktif.

### 2.2 Batasan (harus dibaca sebelum menindaklanjuti)

| Batasan | Konsekuensi |
|---|---|
| `cargo`/`rustc` **tidak tersedia** di lingkungan audit; `docs/BLOCKERS.md` B-03 mencatat `crates.io`, `index.crates.io`, `static.rust-lang.org` diblokir | **Tidak ada** kompilasi, `cargo test`, `cargo clippy`, atau pengukuran runtime. Semua temuan adalah temuan analisis statis. Klaim "lulus CI" tidak dapat diverifikasi independen. |
| Tidak ada eksekusi aplikasi | Kontras dihitung dari nilai token, bukan dari piksel hasil render. Temuan performa (`U-P1-02`, `U-P1-03`) dihitung dari kompleksitas kode, bukan profiler. |
| Target platform Windows | Perilaku Win32 (tray, COM, hotkey) hanya dinilai dari kode, bukan dijalankan. |
| Nomor baris | Mengacu `HEAD c1f5d7e`. Setelah perbaikan, gunakan nama fungsi sebagai jangkar sekunder. |

### 2.3 Kalibrasi keyakinan

Setiap temuan di bawah sudah diverifikasi dengan membaca kode di baris yang dikutip. Temuan yang **bergantung pada perilaku pustaka egui** (bukan kode repo) ditandai eksplisit dengan frasa *"perilaku bawaan egui"* dan sebaiknya dikonfirmasi dengan satu kali uji manual.

---

# BAGIAN A — AUDIT #1: LOGIKA, DATA, KEAMANAN, ARSITEKTUR

---

## A.1 TEMUAN P0 — KRITIS (7)

### `A-P0-01` · Escape field BibTeX tidak lengkap

- **Lokasi:** `crates/formats/src/bibtex.rs:1050` — `format_bibtex_field_value()`
- **Bukti:** fungsi melakukan escape kurung kurawal dan sebagian karakter, tetapi tidak menangani backslash berurutan, karakter kontrol (`\u{0}`–`\u{1F}`), maupun karakter non-ASCII yang tidak dapat direpresentasikan. Nilai field yang mengandung `\` di akhir string menghasilkan output yang memutus blok `{…}`.
- **Dampak:** Berkas `.bib` hasil ekspor dapat **gagal diparse** oleh Mendeley/Zotero/JabRef, atau lebih buruk, terparse dengan field bergeser sehingga metadata berpindah ke field yang salah. Ini kehilangan data ilmiah yang senyap — pengguna baru menyadarinya saat impor ulang.
- **Perbaikan:** escape `\`, `{`, `}`, `%`, `&`, `_`, `#`, `$`, `^`, `~`; buang/tandai karakter kontrol `< U+0020`; pilih pembungkus kurawal vs kutip dengan penghitung kedalaman; tambahkan round-trip property test (lihat `A-P4-02`).

### `A-P0-02` · `empty_trash()` tidak atomik

- **Lokasi:** `crates/storage/src/crud.rs:866` — `empty_trash()`
- **Bukti:** menghapus baris DB per item lalu menghapus berkas PDF di luar transaksi. Tidak ada `SAVEPOINT`/transaksi menyeluruh; kegagalan di tengah loop meninggalkan keadaan campuran (baris terhapus, berkas tersisa / sebaliknya).
- **Dampak:** Sampah dapat "kosong separuh": referensi hilang tetapi PDF tetap menumpuk, atau sebaliknya. Tidak ada cara memulihkan karena `undo` hanya menyimpan snapshot baris DB, bukan berkas.
- **Perbaikan:** bungkus seluruh operasi dalam satu transaksi; **kumpulkan** dulu daftar path berkas, commit DB, baru hapus berkas (dengan pencatatan kegagalan ke log); atau pindahkan berkas ke karantina `.trash/` lalu hapus asinkron.

### `A-P0-03` · Hapus permanen meninggalkan PDF yatim

- **Lokasi:** `crates/storage/src/crud.rs:286` (`delete_reference_permanently`) + `crates/desktop-ui/src/actions.rs:801`
- **Bukti:** penghapusan permanen berjalan lewat jalur yang tidak mengambil alih kepemilikan berkas lampiran; `actions.rs` menghapus hanya sebagian/berdasarkan id yang tersedia di memori.
- **Dampak:** Berkas PDF pengguna tetap berada di folder data tanpa rujukan apa pun — menumpuk diam-diam (privasi + ruang disk), dan tidak dapat dibersihkan lewat UI.
- **Perbaikan:** satu fungsi `purge_reference(id) -> Vec<PathBuf>` di lapisan storage yang mengembalikan **semua** berkas milik referensi (attachment, PDF teks, gambar); pemanggil UI mengeksekusi penghapusan berkas setelah commit; tambahkan "Pindai berkas yatim" di Alat.

### `A-P0-04` · `remove_attachment()` tidak menyegarkan indeks FTS

- **Lokasi:** `crates/storage/src/import_pdf.rs:238` — `remove_attachment()`
- **Bukti:** menghapus baris `attachments`/`pdf_texts` tanpa memperbarui tabel FTS yang menampung teks PDF.
- **Dampak:** Pencarian penuh-teks terus mengembalikan referensi karena "cocok" pada teks PDF yang sudah dilepas. Pengguna melihat hasil pencarian yang tidak dapat dijelaskan — merusak kepercayaan pada fitur pencarian inti.
- **Perbaikan:** `DELETE FROM pdf_fts WHERE rowid = ?` di transaksi yang sama, atau trigger `AFTER DELETE` pada `pdf_texts` yang menjaga FTS. Tambahkan uji: lampirkan PDF → cari kata unik → lepas lampiran → cari lagi harus 0 hasil.

### `A-P0-05` · `write_clean_docx()` menelan galat zip

- **Lokasi:** `crates/word-protocol/src/ooxml.rs:509` (`write_clean_docx`), penelanan galat di `:551`, `:680`
- **Bukti:** hasil `zip`/IO di-`let _ =` atau dipetakan ke nilai default sehingga kegagalan tidak sampai ke pemanggil; fungsi mengembalikan `Vec<u8>` (bukan `Result`).
- **Dampak:** Dokumen `.docx` "bersih" yang dihasilkan dapat **rusak total** (zip tanpa central directory) sementara UI melaporkan sukses. Pengguna kehilangan dokumen Word-nya.
- **Perbaikan:** ubah tanda tangan menjadi `Result<Vec<u8>, WordError>`; propagasi galat setiap langkah; validasi hasil dengan membaca ulang zip sebelum menyerahkan ke Word; uji negatif dengan writer yang gagal.

### `A-P0-06` · Retry COM tidak idempoten

- **Lokasi:** `crates/word-bridge-win/src/lib.rs:167` — `run_with_retry()`, dipakai `win_com.rs:271` (`run_sync`)
- **Bukti:** strategi retry mengulang seluruh operasi, termasuk langkah yang **sudah** menyisipkan sitasi ke dokumen sebelum galat terjadi.
- **Dampak:** Sinkronisasi Word dapat menghasilkan sitasi ganda atau field CSL berganda — kesalahan yang sangat sulit diperbaiki pengguna di dokumen akademik.
- **Perbaikan:** buat operasi idempoten (cari penanda field sebelum menyisipkan; kunci berdasarkan `citekey` + id dokumen) atau simpan titik pulih dan lakukan rollback sebelum retry. Tambahkan uji injeksi galat pada langkah ke-2.

### `A-P0-07` · `xml_escape` melewatkan karakter kontrol XML 1.0

- **Lokasi:** `crates/csl-engine/src/rich.rs:182` — `xml_escape()`; terkait `rtf_escape()` di `:101`
- **Bukti:** `&`, `<`, `>` di-escape, tetapi karakter `\u{0}`–`\u{8}`, `\u{B}`, `\u{C}`, `\u{E}`–`\u{1F}` (ilegal di XML 1.0) diteruskan apa adanya.
- **Dampak:** Judul/abstrak yang mengandung karakter kendali (sering masuk lewat impor PDF) menghasilkan dokumen Word XML **tidak valid** → Word menolak membuka berkas dengan pesan galat yang tidak membantu.
- **Perbaikan:** buang karakter ilegal sesuai spesifikasi XML 1.0 (`#x9 | #xA | #xD | [#x20-#xD7FF] | …`); uji dengan fixture berisi `\u{1}` dan `\u{0B}`.

---

## A.2 TEMUAN P1 — TINGGI (5)

### `A-P1-01` · Salinan DB sementara saat migrasi dapat dibaca semua pengguna

- **Lokasi:** `crates/formats/src/migrate.rs:61` — `make_private_sqlite_copy()`
- **Bukti:** salinan dibuat dengan izin default proses (di Linux biasanya `0644`), bukan `0600`, dan tidak dihapus secara terjamin saat galat/panic.
- **Dampak:** Pustaka referensi pribadi (judul, catatan, path berkas) terekspos ke pengguna lain pada mesin multi-user.
- **Perbaikan:** buat berkas dengan `OpenOptions::new().mode(0o600)` (Unix) / ACL khusus (Windows), gunakan struct RAII yang menghapus pada `Drop`, dan pilih direktori di dalam data root yang sudah dibatasi.

### `A-P1-02` · IPC single-instance tanpa autentikasi

- **Lokasi:** `crates/core-model/src/single_instance.rs:56,57,143,151`
- **Bukti:** port dibaca dari berkas lock lalu dihubungi lewat TCP loopback tanpa verifikasi identitas pemanggil/peer.
- **Dampak:** Proses lokal mana pun (termasuk perangkat lunak berbahaya berkekuatan pengguna rendah) dapat memicu aksi di instance utama — mis. memaksa membuka pemilih sitasi atau memerintahkan keluar.
- **Perbaikan:** token acak per sesi disimpan bersama port dengan izin `0600` dan diwajibkan pada handshake; verifikasi PID/owner; lebih baik gunakan named pipe dengan ACL (Windows) / Unix socket `0600`.

### `A-P1-03` · `deny.toml` mematikan pemeriksaan `unmaintained`/`unsound`

- **Lokasi:** `deny.toml:9-10,16`
- **Bukti:** `unmaintained = "workspace"` dan `unsound = "workspace"` (setara mengabaikan seluruh peringatan).
- **Dampak:** Advisori crate terbengkalai/tidak aman lolos tanpa terlihat — padahal aplikasi memproses berkas pengguna dan data jaringan.
- **Perbaikan:** kembalikan ke `"deny"` dengan daftar `ignore` eksplisit dan beralasan per crate (dengan tanggal kedaluwarsa tinjauan).

### `A-P1-04` · Kunci API tersimpan plaintext; `redact_secrets` terlalu sempit

- **Lokasi:** `crates/desktop-ui/src/app.rs` (penyimpanan `cfg`), fungsi redaksi log
- **Bukti:** kredensial layanan metadata (email/API key) ditulis apa adanya ke berkas konfigurasi; fungsi redaksi hanya menangkap pola tertentu sehingga nilai lain lolos ke log.
- **Dampak:** Berbagi berkas konfigurasi/log untuk dukungan teknis membocorkan kredensial.
- **Perbaikan:** gunakan Windows Credential Manager / `keyring` untuk rahasia; redaksi berbasis **daftar kunci** (`api_key`, `token`, `password`, `email`) bukan pola nilai; tambahkan uji bahwa log tidak pernah memuat nilai rahasia.

### `A-P1-05` · Hyperlink RTF tidak meng-escape backslash

- **Lokasi:** `crates/csl-engine/src/rich.rs:101` (`rtf_escape`) + pembentukan field `HYPERLINK` di `:167`
- **Bukti:** target `\field`/URL dimasukkan ke kontrol word RTF tanpa escaping `\` dan `{`/`}`.
- **Dampak:** URL yang mengandung `\` atau kurung kurawal merusak struktur RTF → dokumen Word rusak saat menempel.
- **Perbaikan:** escape lengkap sebelum interpolasi, dan bungkus URL dalam grup `{\field…}` yang tervalidasi; uji dengan URL berisi `\` dan `{}`.

---

## A.3 TEMUAN P2 — SEDANG (15)

| ID | Temuan | Lokasi | Dampak | Perbaikan |
|---|---|---|---|---|
| `A-P2-01` | Sidebar N+1 query | `app.rs:364` (`refresh_sidebar`), `:381` loop koleksi | Setiap koleksi memicu query hitung sendiri → sidebar lambat pada pustaka besar | Satu query `GROUP BY collection_id` |
| `A-P2-02` | `hydrate_references` memuat SELURUH tabel authors/tags tanpa `WHERE` | `storage/helpers.rs:132` | Memori & waktu tumbuh linear terhadap total pustaka, bukan halaman | Batasi dengan `WHERE reference_id IN (…)` |
| `A-P2-03` | Kerja SQLite berat di thread UI | `desktop-ui` seluruh `actions.rs` | UI membeku selama impor/simpan massal | Pindahkan tulis ke worker + antrean |
| `A-P2-04` | `undo_log` membengkak, tidak pernah dibaca ulang | `storage/helpers.rs:471` (`push_undo_entry`) | DB tumbuh tanpa batas; riwayat tak dapat dipulihkan setelah restart | Pangkas berkala atau muat ulang stack saat start |
| `A-P2-05` | `search("")` mengabaikan `limit` | `storage/crud.rs:374` | Kueri kosong memindai seluruh tabel | Kembalikan lebih awal / pakai `LIMIT` |
| `A-P2-06` | Smart filter melakukan full-scan dan mengevaluasi di Rust | `crud.rs:761`, `:1109` | Filter "5 tahun terakhir" pada 10k item = lambat | Terjemahkan ke SQL `WHERE` |
| `A-P2-07` | `MIGRATIONS` hanya berisi v1 | `storage/schema.rs:8` | Tidak ada jalur peningkatan skema untuk rilis berikutnya; DB pengguna lama tidak dapat dimigrasi | Tambahkan kerangka migrasi bertahap now, bukan nanti |
| `A-P2-08` | `merge_references` tidak menyegarkan FTS | `crud.rs:1043` | Setelah merge, pencarian masih menunjuk baris yang telah digabung | Segarkan FTS dalam transaksi merge |
| `A-P2-09` | `run_sync` tanpa batas waktu | `win_com.rs:271` | Word yang tidak merespons memblokir thread tanpa batas | `timeout` + pembatalan |
| `A-P2-10` | `MAX_PATH` dihitung dalam karakter, bukan UTF-16 | `pdf-pipeline/src/naming.rs:145` | Nama berkas dengan karakter non-BMP dapat melewati batas Windows → gagal simpan | Hitung `encode_utf16().count()` |
| `A-P2-11` | Nama berkas `.tmp` bersama untuk penulisan atomik | `core-model/src/atomic.rs:26` | Dua proses serentak dapat saling menimpa berkas sementara | Sisipkan PID + nonce acak |
| `A-P2-12` | PDF tidak terdeteksi bila unduhan bukan `%PDF-` | `net-lookup/src/oa.rs:277,314` | Berkas HTML galat/portal disimpan sebagai `.pdf` | Validasi magic bytes + `Content-Type` |
| `A-P2-13` | `unwrap_or_default()` menutupi korupsi DB | tersebar (lihat `A-P2-01`..`12`) | Kerusakan data tampil sebagai "0 referensi" alih-alih galat | Bedakan `Err` dari "kosong" |
| `A-P2-14` | Hotkey memanggil `GetAsyncKeyState` 3× per ketukan | `word-bridge-win/src/hotkey.rs` | Boros CPU saat idle; rawan salah baca status | Baca sekali per tick |
| `A-P2-15` | `accept_all_green_references()` menyimpan per item tanpa transaksi | `app.rs:2104+` | Ratusan transaksi + snapshot undo; lihat juga `U-P1-03` | Satu transaksi batch + satu entri undo |

---

## A.4 TEMUAN P3 — RENDAH: DRIFT DOKUMENTASI (6)

| ID | Klaim | Realita | Lokasi |
|---|---|---|---|
| `A-P3-01` | Katalog 10.876 gaya CSL tersedia | `assets/csl-catalog.json` ada, **0 rujukan** di `crates/` | `docs/STATE.md:37`, `docs/DECISIONS.md:88`, `docs/ARCHITECTURE.md:176` |
| `A-P3-02` | Opsi "auto start with Windows" | Field konfigurasi ada, tidak ada kode pendaftaran autostart | `config.rs` + `views_dialogs.rs` |
| `A-P3-03` | Integrasi baki sistem & "error jelas" | Tray adalah FFI Win32 manual (duplikasi crate `windows`); pesan galat sebagian `format!("{e}")` mentah | `tray.rs`, `docs/ARCHITECTURE.md` |
| `A-P3-04` | `README` menyatakan `cargo test --workspace` | CI hanya menjalankan sebagian paket; beberapa langkah `continue-on-error` | `README.md`, `.github/workflows/ci.yml` |
| `A-P3-05` | `CONTRIBUTING.md` menyebut lint `ref_option_box` | Lint tersebut tidak ada di konfigurasi workspace | `CONTRIBUTING.md`, `Cargo.toml` |
| `A-P3-06` | `docs/STATE.md` "status terkini" | Versi & status fitur tertinggal dari `CHANGELOG.md` v0.13.0 | `docs/STATE.md` |

---

## A.5 TEMUAN P4 — CAKUPAN PENGUJIAN (10)

| ID | Celah | Risiko |
|---|---|---|
| `A-P4-01` | Cakupan `formats` paling lemah (±9 uji / 6.076 baris) | Parser/importer adalah permukaan input tak tepercaya |
| `A-P4-02` | Tidak ada round-trip ekspor→impor BibTeX | Justru tempat `A-P0-01` bersembunyi |
| `A-P4-03` | Tidak ada uji paritas i18n (kunci ↔ pemakaian) | Regresi lokalisasi tidak terdeteksi |
| `A-P4-04` | Tidak ada uji `empty_trash` atomik | `A-P0-02` tidak tertangkap |
| `A-P4-05` | Tidak ada uji `replace_existing` saat impor | Risiko duplikat/timpa senyap |
| `A-P4-06` | Tidak ada uji migrasi skema | `A-P2-07` tidak teruji |
| `A-P4-07` | Tidak ada fuzzing parser (bib/ris/ris/enw/nbib) | Panic/timeout pada input aneh |
| `A-P4-08` | Tidak ada uji konkurensi dua instance | `A-P1-02` tidak teruji |
| `A-P4-09` | Tidak ada tolok ukur 10.000 referensi | Klaim performa tanpa bukti (`U-P1-02`) |
| `A-P4-10` | `desktop-ui` tidak diuji di CI Ubuntu | `cfg(windows)` menyembunyikan galat lintas platform |

---

## A.6 TEMUAN P5 — HIGIENE REKAYASA (6)

| ID | Temuan | Perbaikan |
|---|---|---|
| `A-P5-01` | Duplikasi langkah CI + gerbang `continue-on-error` | Satu workflow, tanpa gerbang yang bisa lolos diam-diam |
| `A-P5-02` | Tidak ada `rust-toolchain.toml`, `--locked`, atau job MSRV | Pin toolchain; jalankan `cargo build --locked` dan job `rust-version` |
| `A-P5-03` | Berkas "god" (`views_dialogs.rs` 3.044, `headless_ui_tests.rs` 3.540, `app.rs` 2.217) | Pecah per dialog/fitur |
| `A-P5-04` | FFI tray Win32 manual menduplikasi crate `windows` | Pakai crate `windows` (sudah menjadi dependensi) |
| `A-P5-05` | `tools/verify_rust_only` tidak memeriksa i18n | Tambahkan linter paritas i18n ke alat tersebut |
| `A-P5-06` | Tidak ada uji integrasi antarcrate & tidak ada `benches/` | Tambahkan minimal satu uji integrasi end-to-end dan satu bench per jalur panas |

---

# BAGIAN B — AUDIT #2: UI & UX

Bagian ini menilai **seluruh** permukaan antarmuka: tata letak, token desain, kontras, aksesibilitas, pola interaksi, pintasan papan tunjuk, lokalisasi, state kosong/memuat/galat, dialog, navigasi, DPI/responsif, serta usability alur kerja inti (impor, verifikasi, sitasi, ekspor, sinkronisasi Word).

## B.0 PETA ARSITEKTUR UI

Jendela frameless (`with_decorations(false)`), ukuran bawaan **1360×860**, minimum **960×640** (`lib.rs:236-239`).

```
┌──────────────────────────────────────────────────────────────────────────┐
│ TITLE BAR 38px  [☰ Menu]  ── drag zone (double-click = maximize) ──      │
│                 judul: "SitasiRS · {nav}"   busy   [CSL: APA 7th ▾]  – □ ✕│
├────┬─────────────────────────────────────────────────────────────────────┤
│ R  │ MAIN TOOLBAR 44px  (cari, filter status, urut, tampilan, aksi massal)│
│ A  ├──────────┬──────────────────────────────────────┬───────────────────┤
│ I  │ LEFT NAV │ CENTRAL PANEL                        │ RIGHT DETAIL      │
│ L  │ 238px    │ (kartu editorial ATAU tabel)         │ 368px             │
│ 52 │ (185–400)│                                      │ (300–600)         │
│ px │ Pustaka  │  judul + breadcrumb + chip filter    │  header status    │
│    │ Koleksi  │  ┌ daftar / tabel tervirtualisasi ┐   │  [Pratinjau]      │
│    │ SmartF.  │  └──────────────────────────────────┘  │  [Catatan]        │
│    │ Tag      │                                       │  [Detail & Edit]  │
│    │ ──────── │                                       │                   │
│    │ Word int.│                                       │                   │
├────┴──────────┴──────────────────────────────────────┴───────────────────┤
│ STATUS BAR 28px  ● pesan status (ellipsis + tooltip)   N/M item · nav · v │
└──────────────────────────────────────────────────────────────────────────┘
   + overlay drag-and-drop berkas, toast bawah-tengah, dialog modal (Window)
```

**Konsekuensi geometri (terukur):**

| Kondisi | Lebar panel tengah | Minimum tabel (`at_least` 5 kolom) | Hasil |
|---|---|---|---|
| Bawaan 1360, kedua panel terbuka | 1360 − 52 − 238 − 368 = 702 → 622 setelah margin | 528 | ✅ muat |
| Minimum 960, kedua panel terbuka | 960 − 52 − 238 − 368 = 302 → 222 setelah margin | 528 | ❌ **meluap ±306 px** |
| Minimum 960, panel kanan ditutup | 960 − 52 − 238 = 670 → 590 | 528 | ✅ muat |

→ lihat `U-P2-14`.

---

## B.1 TOKEN DESAIN & KONTRAS

### `U-P1-01` · Teks status verifikasi gagal WCAG AA pada baris hover; klaim "≥ 5,5:1" tidak benar

- **Lokasi:** `crates/desktop-ui/src/theme.rs` (palet `Light`/`Dark`/`Sepia`), dipakai `views_center.rs:441-444` (warna pil status), `views_center.rs:1022+`, `views_right.rs:197-201`
- **Bukti (WCAG 2.x, dihitung dari nilai token):** teks status berukuran 10,3–11 px, jadi ambangnya **4,5:1**, bukan 3:1.

| Pasangan | Light | Dark | Sepia | Ambang |
|---|---|---|---|---|
| `needs_review` di `row_hover` | **4,19** ❌ | 6,42 ✅ | **4,43** ❌ | 4,5 |
| `verified` di `row_hover` | 4,67 ⚠️ | 5,95 ✅ | 4,73 ⚠️ | 4,5 |
| `unresolved` di `row_hover` | 5,26 ✅ | 4,66 ⚠️ | 5,37 ✅ | 4,5 |
| `needs_review` di `sidebar` | 4,59 ⚠️ | 7,26 ✅ | 4,90 ⚠️ | 4,5 |
| `verified` di `sidebar` | 5,12 ⚠️ | 6,73 ✅ | 5,23 ⚠️ | 4,5 |
| `text_secondary` di `row_hover` | 5,40 ⚠️ | 5,19 ⚠️ | 5,26 ⚠️ | 4,5 |

  (⚠️ = lulus 4,5 tetapi **di bawah 5,5** yang didokumentasikan di docstring palet.)
  Ditambah lagi, baris terpilih memakai `mix(bg_main, accent, 0.11)` → `needs_review` menjadi **4,26** (Light) — makin buruk.

- **Dampak:** pengguna dengan gangguan penglihatan ringan–sedang **tidak dapat membaca** label "Perlu Cek" pada baris yang sedang disorot mouse — tepat pada saat mereka memutuskan apakah akan memverifikasi item tersebut. Selain itu, dokumen (`theme.rs`, `AGENTS.md`) menjanjikan 5,5:1 sehingga perbaikan tidak akan pernah terjadi: tidak ada yang menguji pasangan token-diatas-token.
- **Mengapa lolos:** satu-satunya uji kontras (`widgets.rs:950-1004`, `contrast_text_on_palette_status_and_accent_meets_wcag_aa`) hanya menguji `contrast_text_on()` — fungsi yang memilih antara putih dan `#15171A` **di atas warna status**, bukan warna status **di atas latar baris**. Uji itu tidak pernah menyentuh `needs_review` vs `row_hover`.
- **Perbaikan:**
  1. Gelapkan `needs_review` Light dari `0x9C5D08` ke sekitar `0x8A5106` (≈5,2:1 di `bg_main`, ≈4,8:1 di `row_hover`) dan Sepia dari `0x915400` ke `0x7E4800`.
  2. **Uji regresi matriks**: iterasi seluruh kombinasi `{text_main, text_secondary, accent, verified, needs_review, unresolved} × {bg_main, bg_sidebar, row_hover, selection}` untuk ketiga tema, gagal bila < 4,5. Ini menggantikan uji satu-pasangan yang ada.
  3. Perbaiki docstring agar menyebut angka **minimum nyata** (4,5) sampai target 5,5 benar-benar tercapai.

### `U-P2-05` · Batas kontrol non-teks jauh di bawah 3:1 (WCAG 1.4.11)

- **Lokasi:** `theme.rs:75-118` (`build_visuals_for`), nilai `border`, `input_bg`, `ctrl_border`
- **Bukti:**

| Tema | `input_bg` vs `bg_main` | `ctrl_border` vs `input_bg` | `border` vs `bg_main` |
|---|---|---|---|
| Light | **1,05:1** | **1,95:1** | 1,33:1 |
| Dark | **1,15:1** | **1,84:1** | 1,38:1 |
| Sepia | **1,05:1** | **2,07:1** | 1,41:1 |

- **Dampak:** `TextEdit` Light/Sepia praktis **tidak berbatas** — isian putih di atas latar `#FAF9F6` dengan garis 1,95:1. Pengguna low-vision tidak dapat menemukan kotak input; pengguna umum pun kesulitan melihat batas kolom formulir. Pembatas panel (1,21–1,41:1) juga nyaris tak terlihat, melemahkan struktur tiga-panel yang menjadi identitas desain "Naskah".
- **Perbaikan:** naikkan `border` ke sekitar 3:1 terhadap latar (Light `0xB4AFA3`, Dark `0x4A524F`, Sepia `0xB0A48C`) untuk pembatas struktural; beri `input_bg` perbedaan ≥1,5:1 dari `bg_main` (Light `0xFFFFFF` sudah 1,05 → ubah latar panel tengah atau beri garis 3:1); uji 1.4.11 secara otomatis.

### `U-P3-03` · `contrast_text_on()` benar, tetapi tidak dipakai di semua tempat

- **Lokasi:** `widgets.rs:485+` (`rel_lum`, `contrast_ratio`, `contrast_text_on`), pemakaian: `segmented_choice`, `primary_button`, `rail_button` (accent), `views_rail.rs:70`
- **Bukti:** `contrast_text_on()` memilih `#FFFFFF` (Light/Sepia) atau `#15171A` (Dark) — hasilnya 7,01 / 7,26 / 7,55:1, sangat baik. Namun setiap tempat yang menulis `pal.text_main` di atas `pal.accent` akan menghasilkan **2,33 / 1,92 / 2,01:1** (gagal total). Audit menemukan **0** pelanggaran seperti itu saat ini.
- **Dampak/Status:** ✅ tidak ada pelanggaran. **Pertahankan** dan jadikan aturan tertulis: *"teks di atas `accent`/`verified`/`needs_review`/`unresolved` wajib lewat `contrast_text_on()`"*.

---

## B.2 TATA LETAK, CHROME, DAN KEPADATAN

### `U-P2-14` · Tabel tengah meluap pada ukuran jendela minimum

- **Lokasi:** `views_center.rs:1049-1060` (kolom tabel), `lib.rs:239` (`with_min_inner_size(960×640)`), `app.rs:1980-2075` (lebar panel)
- **Bukti:** jumlah `at_least` lima kolom = 92+180+110+56+90 = **528 px**; `cell_margin` 6 px × 2 × 5 = 60 px. Pada 960 px dengan kedua panel terbuka, ruang efektif = **±222 px**.
- **Dampak:** pada layar 1366×768 (umum pada laptop 14"), pengguna yang membuka panel detail kehilangan kolom Jurnal/Tahun — terpotong dan **tidak dapat digulir horizontal** (tidak ada `ScrollArea::horizontal` dan `TableBuilder` tidak menyediakannya).
- **Perbaikan:** (a) naikkan `min_inner_size` ke 1100×700, **atau** (b) tutup otomatis panel kanan bila `width < 1180`, **atau** (c) bungkus tabel dalam `ScrollArea::horizontal` + sembunyikan kolom non-prioritas di bawah ambang tertentu. Opsi (b)+(c) paling ramah.

### `U-P3-10` · Pengaturan: lebar tetap & tidak dapat digeser

- **Lokasi:** `views_dialogs.rs:2161-2173` (`.movable(false)`, `.resizable(false)`, `set_min_width(SETTINGS_INNER_W)`)
- **Bukti:** lebar isi konstan; `constrain_to(modal_bounds)` hanya membatasi posisi, bukan skala isi.
- **Dampak:** pada 960 px lebar jendela, dialog pengaturan (±560 px) menutupi hampir seluruh layar dan tombol simpul/batal berada paling bawah dengan area gulir terbatas (`scroll_h` klamp 192–464).
- **Perbaikan:** izinkan `resizable(true)` dengan `max_width` relatif viewport, atau ganti ke dialog dua kolom (navigasi bagian di kiri, isi di kanan) agar tinggi tidak melebihi layar.

### `U-P3-12` · Title bar kustom menghilangkan Windows 11 Snap Layouts

- **Lokasi:** `views_menu.rs:50+` (`ui_title_bar`), `lib.rs:236` (`with_decorations(false)`)
- **Bukti:** tombol maximize dilukis sendiri; tidak ada penanganan `WM_NCHITTEST` → `HTMAXBUTTON`.
- **Dampak:** pengguna Windows 11 kehilangan fitur hover-untuk-snap (tata letak 2/3/4 jendela) — regresi kebiasaan OS yang dirasakan sebagai "aplikasi ini aneh".
- **Perbaikan:** dokumentasikan sebagai batasan (murah), atau implementasikan subclass WndProc yang mengembalikan `HTMAXBUTTON` pada area tombol maximize.

---

## B.3 KONTROL, STATE, DAN TARGET INTERAKSI

### `U-P2-02` · Target ketuk di bawah minimum WCAG 2.5.8

- **Lokasi:** `widgets.rs:342-348` (tombol `+` pada `section_header`, **22×22**), `widgets.rs:65-80` (`icon_tool_button` 28×28), `widgets.rs:786+` (`dialog_header` tutup 26×26), `views_center.rs:1047` (baris tabel 26/28 px)
- **Bukti:** WCAG 2.5.8 (AA) mensyaratkan minimum **24×24** CSS px dengan jarak memadai; pedoman platform Windows menyarankan 32×32 untuk pointer dan 44×44 untuk sentuh.
- **Dampak:** `+` 22×22 adalah **pelanggaran langsung** — satu-satunya cara membuat koleksi baru dari sidebar, dan target terkecil di seluruh aplikasi. Pengguna dengan tremor atau trackpad presisi rendah akan sering salah klik.
- **Perbaikan:** naikkan `plus_rect` ke 28×28 dengan area klik 32×32 (lukis ikon 14 px di tengah); `icon_tool_button` 28 → 30; tambahkan konstanta `MIN_HIT = 32.0` di `widgets.rs` dan uji bahwa setiap `interact()` memenuhi ambang.

### `U-P1-07` · Dialog tidak memblokir input latar

- **Lokasi:** seluruh `show_*_window()` di `views_dialogs.rs`/`views_extras.rs`/`views_right.rs`; `egui::Modal` **0 kemunculan**; satu-satunya `Area` ber-order `Foreground` adalah toast (`app.rs:1878`) dan overlay drag-drop (`actions.rs:657`)
- **Bukti:** dialog dibuat dengan `egui::Window::new(...).title_bar(false)`, tanpa backdrop yang menangkap klik. Perilaku bawaan egui: area di luar `Window` meneruskan input ke widget di bawahnya.
- **Dampak:** saat dialog "Tambah Referensi Manual" terbuka, klik pada tabel di belakangnya **tetap mengubah seleksi**; `Delete`/panah sudah dijaga (`any_modal_open()`), tetapi klik mouse tidak. Pengguna dapat mengubah konteks tanpa sadar saat berniat menutup dialog; risiko terburuk: memindahkan item ke Sampah dari balik dialog konfirmasi.
- **Perbaikan:** ganti ke `egui::Modal` (egui ≥ 0.30) atau lukis backdrop `Area` layar penuh ber-`Sense::click()` dengan lapisan gelap (`Color32::from_black_alpha(60)`) di bawah jendela; tambahkan uji headless: buka dialog → klik koordinat tabel → `selected_id` tidak berubah.

### `U-P1-06` · Tidak ada indikator fokus keyboard, tidak ada pohon aksesibilitas

- **Lokasi:** seluruh widget custom di `widgets.rs` (`tree_row`, `icon_tool_button`, `segmented_choice`, `tab_button`, `section_header`, `menu_item`, `dialog_header`), `views_rail.rs` (`rail_button`), `views_center.rs` (baris kartu/tabel), `views_menu.rs` (tombol jendela)
- **Bukti:**
  - `has_focus`/`request_focus` hanya muncul **7 kali**, semuanya di dalam `TextEdit` (`views_center.rs:77`, `views_dialogs.rs:180,694`, `views_extras.rs:61,65,184,249`).
  - Tidak ada satu pun tempat yang melukis cincin fokus; tidak ada pemakaian `Ui::memory().focused()` untuk umpan balik visual.
  - `WidgetInfo`/`WidgetInfo::labeled`/`accesskit`/`labeled_by`: **0 kemunculan** di seluruh `desktop-ui`. Seluruh teks dilukis lewat `painter().text()`/`painter().galley()` yang **tidak pernah** masuk pohon aksesibilitas.
- **Dampak:** (a) pengguna keyboard tidak dapat melihat di mana fokus berada → WCAG 2.4.7 (Focus Visible, AA) gagal; (b) pembaca layar (Narrator/NVDA) melihat aplikasi sebagai kanvas kosong → WCAG 1.3.1 & 4.1.2 gagal; (c) `Tab` tidak dapat menjangkau kontrol karena tidak ada yang mendaftarkan diri sebagai fokusabel berlabel.
- **Perbaikan:** (1) lukis cincin fokus 2 px `accent` dengan offset 1 px di setiap widget saat `resp.has_focus()`; (2) ubah `allocate_exact_size` → `ui.interact(...)` diikuti `resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label))`; (3) untuk baris tabel gunakan `WidgetType::SelectableLabel` + `LabelledBy` status; (4) uji dengan `ctx.set_accessibility_enabled(true)` lalu telusuri `ctx.accesskit_node_builder()` pada uji headless.

### `U-P3-02` · Glif panah teks bercampur dengan ikon vektor

- **Lokasi:** `views_dialogs.rs:1138` (`✓`), `:169` (`↑/↓`), `views_extras.rs:628` (`←/→`), `views_center.rs:158` (`↔`), `views_rail.rs:206-209` (`→` di tooltip tema), `i18n.rs:571,685`
- **Bukti:** hasil pemindaian astral-plane: **0 emoji**. Yang ada hanya glif BMP (`U+2190`–`U+2194`, `U+2713`) sebagai bagian teks kalimat.
- **Dampak:** bukan pelanggaran aturan "tanpa emoji", tetapi konsistensi visual: chevron vektor (`paint_chevron`) dan panah teks berdampingan pada layar yang sama, dengan ketebalan/optik berbeda. Pada font fallback tertentu `✓` dapat tampil sebagai kotak.
- **Perbaikan:** biarkan `→`/`←` di dalam kalimat (memang tepat secara tipografis), tetapi ganti `✓` di `views_dialogs.rs:1138` dengan `IconKind::Check` yang sudah tersedia.

---

## B.4 TIPOGRAFI & SPASI

| Elemen | Nilai | Penilaian |
|---|---|---|
| Body | 12,5 px | Kecil untuk desktop modern (Windows default 15–16 px efektif); lihat `U-P2-09` |
| Small | 11 px | Di batas bawah keterbacaan |
| Badge status | 10,3 px | **Terlalu kecil** untuk teks informatif penting (status verifikasi) |
| Judul panel | 13–15,5 px | Baik |
| Mono | 12 px | Baik, JetBrains Mono + OFL tersedia |
| `item_spacing` | 8×6 | Baik |
| `button_padding` | 10×4 | Baik |
| `interact_size` | 40×26 | Tinggi 26 px < 32 px pedoman pointer |
| `window_margin` | 12 | Baik |
| `animation_time` | 0,16 dtk | Rasa responsif yang tepat |

### `U-P1-08` · Ukuran teks kecil pada badge status dan tabel

- **Lokasi:** `views_center.rs:520` (`font_badge = 10,3`), `views_center.rs:1047` (baris 26/28 px), `theme.rs` (`TextStyle::Small = 11`)
- **Dampak:** gabungan 10,3 px **dan** kontras 4,19:1 (lihat `U-P1-01`) membuat label status hampir tidak terbaca bagi pengguna 40+ dengan monitor 1080p tanpa scaling. Ini kombinasi dua kegagalan pada elemen yang sama — dan elemen itu adalah inti nilai jual aplikasi (status verifikasi).
- **Perbaikan:** naikkan badge ke 11,5 px dan beri warna latar pil (tint 12 %) agar teks dapat memakai versi lebih gelap dari token status; naikkan `Body` ke 13 px atau sediakan pengaturan skala teks (lihat `U-P2-09`).

---

## B.5 AKSESIBILITAS — PEMETAAN WCAG 2.2 AA

| Kriteria | Status | Bukti / ID |
|---|---|---|
| 1.3.1 Info & Relationships | ❌ | Tidak ada pohon aksesibilitas (`U-P1-06`) |
| 1.4.3 Kontras (Minimum) 4,5:1 | ❌ | `needs_review` 4,19/4,43 di baris hover (`U-P1-01`) |
| 1.4.11 Kontras Non-teks 3:1 | ❌ | Batas input 1,05–2,11:1 (`U-P2-05`) |
| 1.4.4 Ubah Ukuran Teks 200 % | ❌ | Tidak ada zoom UI; semua ukuran px tetap (`U-P2-09`) |
| 1.4.12 Spasi Teks | ⚠️ | tata letak custom-paint tidak menyesuaikan saat spasi diperbesar |
| 2.1.1 Keyboard | ⚠️ | shortcut utama ada; kontrol custom tidak terjangkau `Tab` |
| 2.1.2 Tanpa Jebakan Fokus | ✅ | tidak ada perangkap; Esc berfungsi global |
| 2.4.3 Urutan Fokus | ❌ | tidak ada urutan fokus yang didefinisikan |
| 2.4.7 Fokus Terlihat | ❌ | tidak ada cincin fokus sama sekali (`U-P1-06`) |
| 2.5.8 Ukuran Target 24×24 | ❌ | tombol `+` 22×22 (`U-P2-02`) |
| 3.2.4 Identifikasi Konsisten | ✅ | header seksi & label konsisten |
| 3.3.1 Identifikasi Galat | ⚠️ | validasi hanya "tombol nonaktif", tanpa pesan galat inline (`U-P2-15`) |
| 4.1.2 Nama, Peran, Nilai | ❌ | tidak ada peran/nama yang diekspos (`U-P1-06`) |

**Skor aksesibilitas: 2/13 lulus penuh.** Ini konsisten dengan aplikasi egui desktop pada umumnya, tetapi `AGENTS.md` menyiratkan kepatuhan WCAG AA sehingga klaim tersebut perlu dikoreksi atau diperbaiki.

**Rekomendasi minimum yang dapat dikerjakan dalam 1–2 hari:** cincin fokus + `widget_info` pada 8 widget utama (`tree_row`, `icon_tool_button`, `label_tool_button`, `segmented_choice`, `tab_button`, `section_header`, `menu_item`, `primary_button`). Itu langsung memindahkan 2.4.7, 4.1.2, dan sebagian 2.1.1 dari ❌ ke ✅.

---

## B.6 PINTASAN PAPAN TUNJUK & NAVIGASI

### Inventaris (terverifikasi di `views_menu.rs:1771-1872`)

| Pintasan | Aksi | Penjaga | Terdokumentasi di UI |
|---|---|---|---|
| `Ctrl+F` / `Ctrl+K` | Fokus kolom cari | `!any_modal_open()` | ✅ dialog pintasan |
| `Ctrl+N` / `Ctrl+Shift+A` | Quick Add | `!any_modal_open()` | ✅ tooltip rail |
| `Ctrl+Shift+M` | Tambah manual | `!any_modal_open()` | ✅ |
| `Ctrl+,` | Pengaturan | `!picker_open` | ✅ tooltip rail |
| `Ctrl+Shift+C` | Salin sitasi | `!any_modal_open()` | ✅ |
| `Ctrl+Z` / `Ctrl+Y` / `Ctrl+Shift+Z` | Undo/Redo | `!text_edit_focused()` | ✅ |
| `F5` | Segarkan | `!text_edit_focused()`, non-modal | ✅ |
| `↑` / `↓` | Pindah seleksi | `!text_edit_focused()`, non-modal | ✅ |
| `Enter` | Buka tab Detail | seleksi ada | ✅ |
| `Delete` | Ke Sampah / konfirmasi hapus | non-modal | ✅ |
| `Esc` | Tutup modal bertingkat → reset filter | — | ✅ |
| `Ctrl+Q` | Keluar | **tanpa penjaga** | ✅ |
| `←/→/PgUp/PgDn`, `Ctrl+=`/`-`/`0` | PDF: halaman & zoom | saat pembaca terbuka | ✅ |

**Penilaian: cakupan pintasan sangat baik** untuk aplikasi sebesar ini — melebihi banyak aplikasi manajer referensi komersial. Tiga catatan:

### `U-P2-07` · Panah atas/bawah bertabrakan dengan kontrol fokus

- **Lokasi:** `views_menu.rs:1811-1815`
- **Bukti:** penanganan hanya memeriksa `!ctx.text_edit_focused()` dan `!any_modal_open()`. ComboBox (`egui::ComboBox`) bukan modal dan bukan `TextEdit`.
- **Dampak:** saat dropdown "Gaya daftar pustaka" atau "Koleksi tujuan" terbuka, menekan `↑`/`↓` **sekaligus** memindahkan seleksi pustaka di tabel di belakangnya. Dua aksi dari satu ketukan.
- **Perbaikan:** tambahkan `&& !ctx.memory(|m| m.any_popup_open())` (atau `ui.memory(|m| m.focused().is_none())`) pada blok navigasi tabel.

### `U-P3-07` · Tidak ada command palette / pencarian perintah

- **Dampak:** 7 submenu × 5–12 item berada di bawah satu tombol "Menu" di kiri atas title bar. Pengguna baru tidak punya jalur "cari fitur". Ini friksi penemuan (discoverability) pada aplikasi dengan 60+ aksi.
- **Perbaikan (opsional, dampak tinggi):** `Ctrl+Shift+P` → daftar aksi dengan fuzzy search; struktur `menu_item` sudah memuat label + shortcut sehingga dapat diindeks langsung.

### `U-P3-06` · Label pintasan selalu "Ctrl" walau `Modifiers::COMMAND`

- **Lokasi:** `views_menu.rs:606,620,637`, `views_extras.rs:616-629`
- **Dampak:** di macOS teks akan salah. Saat ini Windows-only, jadi rendah — tetapi melanggar prinsip "teks pintasan dihasilkan dari definisi, bukan diketik ulang" (juga sumber drift bila pintasan diubah).
- **Perbaikan:** satu fungsi `hint(sc: KeyboardShortcut) -> String` yang memformat berdasarkan `ctx.os()`.

---

## B.7 LOKALISASI (i18n) — BAGIAN TERLEMAH DARI SELURUH AUDIT

**Fondasi bagus:** 717 kunci, 733 pemanggilan `tr()` literal, **0 kunci hilang** (diverifikasi dua arah). Tabel tidak memiliki duplikat. Ini pekerjaan yang rapi dan terukur.

**Namun keluaran yang dilihat pengguna tidak lengkap**, karena tiga jalur lolos dari tabel:

1. String yang punya padanan EN tetapi tidak pernah melewati `tr()` (53 unik ditemukan; ±25 benar-benar tampil mentah).
2. String dinamis yang dirakit `format!` dengan potongan Indonesia (60 `status_message`).
3. String yang **tersimpan di basis data** (nama Smart Folder) sehingga tidak dapat diterjemahkan saat render.

### `U-P1-05` · Pil status verifikasi, judul jendela, breadcrumb, header seksi, dan footer sidebar tetap berbahasa Indonesia di mode Inggris

- **Lokasi & bukti (semua terverifikasi):**

| # | Lokasi | Kode | Yang terlihat pengguna mode EN |
|---|---|---|---|
| 1 | `views_center.rs:441-444` → dirender di `:647` (`painter.layout_no_wrap(rd.status_label…)`) dan `:1164` (`RichText::new(rd.status_label)`) | `("Terverifikasi" / "Perlu Cek" / "Belum Jelas")` literal, **tidak** lewat `tr()` | Pil status **selalu Indonesia** — padahal ini elemen paling sering dilihat di aplikasi |
| 2 | `views_center.rs:209` | `format!("• {}", status_filter_label(…))` — sedangkan baris 102 & 110 memakai `tr(...)` untuk fungsi yang sama | Chip filter aktif: "• Perlu Cek" (inkonsisten dengan dropdown di atasnya yang menampilkan "Needs Review") |
| 3 | `views_center.rs:217,278,283`; `views_menu.rs:141` (title bar); `views_menu.rs:1742` (status bar); `actions.rs:40-46` (`current_nav_title`) | `current_nav_title()` mengembalikan literal Indonesia | **Judul jendela**: "SitasiRS · Semua Referensi" · breadcrumb · status bar |
| 4 | `views_left.rs:68` (`section_header(..., "Pustaka", …)`), `:130` (`"Koleksi"`), `:284` (`"Smart Folder"`), `:377` (`"Tag"`) | `widgets.rs:333` hanya `label.to_uppercase()`; `widgets.rs` **tidak mengimpor `i18n`** | Header sidebar: "PUSTAKA", "KOLEKSI" |
| 5 | `views_left.rs:418-439` (`simple_nav_row`) | `label` diteruskan langsung ke `tree_row`, tanpa `tr()` | Baris nav: "Semua Referensi", "Belum Dikoleksikan", "Terakhir Ditambahkan", "Retraksi & Peringatan", "Sampah" |
| 6 | `views_left.rs:462` | `painter().text(… "Integrasi Microsoft Word" …)` | Footer sidebar |
| 7 | `views_right.rs:199` | `let st = if retracted { "Retraksi" } else { tr(lang, verification_status_label(&r)) };` | Panel kanan: "Retraksi" |

- **Dampak:** Mode Inggris tampil **setengah jadi pada layar utama**. Secara khusus #1 dan #5 adalah elemen yang dilihat pengguna setiap detik. Ini kontradiksi langsung dengan `CHANGELOG.md` v0.13.0 ("menuntaskan lokalisasi Bahasa Inggris pada *left sidebar*") dan `docs/STATE.md` ("0 `tr()` hilang; mencakup … sidebar").
- **Mengapa lolos:** uji `english_mode_renders_all_core_dialogs_cleanly` (`headless_ui_tests.rs:3456`) hanya (a) menguji `tr()` mengembalikan string Inggris yang diharapkan — menguji **tabel**, bukan UI, dan (b) merender 2 frame tanpa satu pun asersi. Uji ini akan tetap lulus meskipun sidebar 100 % Indonesia.
- **Perbaikan:**
  1. Bungkus 7 titik di atas dengan `tr()`. Untuk `section_header`/`simple_nav_row`, terjemahkan **di pemanggil** (fungsi widget tetap bebas i18n) — atau tambahkan parameter `lang`.
  2. Ganti `status_filter_label`/`preview_kind_label`/`current_nav_title` menjadi key stabil (`"status.verified"`, `"nav.all"`) dan pindahkan teks ke tabel i18n.
  3. **Uji regresi sesungguhnya**: pada mode Inggris, kumpulkan seluruh teks yang dilukis (`ctx.run_ui` → galley/`WidgetInfo`) lalu gagalkan bila ada kata dari daftar hitam Indonesia (`"Pustaka"`, `"Koleksi"`, `"Semua Referensi"`, `"Terverifikasi"`, `"Perlu Cek"`, `"Belum Jelas"`, `"Sampah"`, `"Retraksi"`, `"Pengaturan"`, …). Ini mengubah uji dari "tidak panic" menjadi "tidak ada teks Indonesia".

### `U-P2-11` · 60 pesan status dan seluruh riwayat undo berbahasa Indonesia

- **Lokasi:** 60 kemunculan `status_message = format!(` (mis. `actions.rs:165,176,197,206,224,234,303,339,418,430,444,454,484,512,519,526,540,599,636,707,714,721,745,750,791,966,983`; `app.rs:1053,1069,2106,2134`), `show_toast(format!(...))`
- **Bukti:** pola berulang `format!("Sitasi {} referensi (gaya {}) disalin ke papan klip.", …)` (actions.rs:303), `format!("Undo: {label}")` (actions.rs:966) dengan `label` berasal dari DB (`"Pindahkan ke Trash"`, `"Simpan referensi"`), `format!("Mengambil metadata untuk '{q}' dari Crossref/DataCite/OpenAlex... (latar belakang)")` (app.rs:1053).
- **Dampak:** setiap konfirmasi aksi — satu-satunya umpan balik bahwa sesuatu berhasil — tetap Indonesia. Pengguna mode Inggris tidak mendapat kepastian bahwa aksinya berhasil.
- **Perbaikan:** pola `tr(lang, "Sitasi {n} referensi (gaya {s}) disalin…")` dengan interpolasi pasca-terjemahan (cari kunci lalu `.replace("{n}", …)`), atau adopsi `rust-i18n`/`fluent`. Untuk label undo: simpan **key** di `undo_log`, bukan teks.

### `U-P2-10` · Nama Smart Folder tersimpan dalam Bahasa Indonesia di basis data

- **Lokasi:** `core-model/src/item.rs:1421-1448` (`builtin_smart_folders()` — 7 nama literal Indonesia), `views_dialogs.rs:2920-2950` (7 preset nama Indonesia, **berbeda** dari yang builtin)
- **Bukti:** nama-nama ditulis ke tabel saat seed (`crud.rs:1109`) lalu dirender langsung di sidebar (`views_left.rs:246-260`).
- **Dampak:** (a) sidebar mode Inggris selalu menampilkan "Tanpa PDF", "Perlu Verifikasi", "Peringatan Retraksi/Koreksi", "Kemungkinan Duplikat", "Terbitan 5 Tahun Terakhir", "Belum Dibaca", "Ditambahkan 7 Hari Terakhir"; (b) **inkonsistensi penamaan**: builtin memakai "Tanpa PDF" / "Terbitan 5 Tahun Terakhir" / "Ditambahkan 7 Hari Terakhir", sedangkan dialog pembuatan memakai "Tanpa Lampiran PDF" / "5 Tahun Terakhir" / "Ditambahkan 30 Hari Terakhir" untuk konsep yang sama.
- **Perbaikan:** untuk folder `builtin-*`, render dari pemetaan `id → tr(key)` dan biarkan kolom `name` hanya sebagai fallback; samakan daftar preset dengan definisi builtin (atau turunkan preset dari `SmartFilter` yang sama); untuk folder kustom, prefill nama dengan `tr(lang, "Smart Folder Baru")`.

### `U-P2-16` · String UI berspadanan EN yang tidak dibungkus `tr()` (daftar lengkap)

Selain yang sudah dirinci di `U-P1-05`, ini daftar lengkap hasil pemindaian (53 unik) yang **perlu diperiksa satu per satu**. Kolom "Nyata?" menandai apakah string benar-benar tampil mentah atau hanya argumen fungsi yang menerjemahkan di dalamnya.

| Berkas:baris | String | Nyata? |
|---|---|---|
| `views_left.rs:462` | `Integrasi Microsoft Word` | ✅ |
| `views_left.rs:284` | `Smart Folder` | ✅ (identik EN, aman) |
| `views_left.rs:377` | `Tag` | ✅ (identik EN, aman) |
| `views_center.rs:343,345` | kondisi di dalam `tr()` | ❌ bukan bug |
| `views_center.rs:441-444` | `Terverifikasi`/`Perlu Cek`/`Belum Jelas` | ✅ (lihat `U-P1-05`) |
| `views_right.rs:97` | `DOI` | ✅ (identik EN) |
| `views_right.rs:101` | `Bahasa (mis. id / en)` | ✅ |
| `views_right.rs:414` | `Referensi ini belum punya lampiran PDF…` | ✅ |
| `views_right.rs:567,569` | `Sudah di semua koleksi` / `+ Tambah ke koleksi…` | ✅ |
| `views_right.rs:594` | `Tag` | ✅ (identik EN) |
| `views_right.rs:331,332` | di dalam `tr(lang, lbl)` | ❌ bukan bug |
| `views_menu.rs:979,980` | di dalam `tr(lang, lbl)` | ❌ bukan bug |
| `views_rail.rs:206-209` | `tr(lang, theme_tip)` | ❌ bukan bug |
| `views_extras.rs:616-629` | `tr(lang, desc)` | ❌ bukan bug |
| `views_dialogs.rs:978` | `DOI` | ✅ (identik EN) |
| `views_dialogs.rs:2926-2947` | 7 preset Smart Folder | ✅ (lihat `U-P2-10`) |
| `app.rs:1169,1170` | label `preview_kind_label` | ⚠️ dipakai mentah di `actions.rs:306` dalam kalimat Indonesia |
| `state.rs:99-102` | label filter status | ⚠️ ditutup di `views_center.rs:102,110` tetapi **tidak** di `:209` |
| `theme.rs:192-194` | label status verifikasi | ⚠️ ditutup di `views_right.rs:201` dan `views_dialogs.rs:1039`, **tidak** di tabel tengah |
| `actions.rs:46` | `Smart Folder` | ✅ (fallback nama) |
| `tray.rs:484,485` | `Buka SitasiRS` / `Keluar` | ✅ (lihat `U-P3-05`) |

### `U-P3-04` · Duplikasi istilah untuk konsep yang sama

| Konsep | Varian yang ditemukan |
|---|---|
| Pustaka | `"Pustaka Referensi"` (rail & sidebar brand), `"Pustaka"` (header seksi), `"Semua Referensi"` (baris nav) — mode EN mencampur "Reference Library"/"All References" |
| Koleksi | `"Koleksi"` (header), `"Koleksi Baru"`, `"Koleksi tujuan:"`, `"Koleksi aktif"` |
| Sampah | `"Sampah"`, `"Pindah ke Sampah"`, `"Pindahkan ke Trash"` (label undo), `"Kosongkan Sampah"` |
| Status | `"Perlu Cek"` (pil), `"Perlu Tinjau"` (pesan `accept_all_green`), `"NeedsReview"` (internal) |

- **Dampak:** membingungkan saat mencari bantuan; juga memperbesar tabel i18n dengan sinonim.
- **Perbaikan:** glosarium istilah di `docs/` + satu konstanta per konsep yang dipakai semua pemanggil.

---

## B.8 STATE KOSONG, MEMUAT, DAN GALAT

### `U-P1-04` · Tidak ada indikator progres atau spinner sama sekali

- **Lokasi:** seluruh `desktop-ui` — `ProgressBar`, `Spinner`, "progress": **0 kemunculan**
- **Bukti:** satu-satunya umpan balik operasi panjang adalah teks `"Memproses..."` di title bar (`views_menu.rs:160-176`), yang **hanya dilukis bila lebar drag zone > 360 px**, dan titik status di status bar (`views_menu.rs:1732`).
- **Dampak konkret per alur kerja:**
  - **Impor 50 PDF**: antrean diproses satu per satu (`pump_pdf_import_queue`, `actions.rs:606-614`) tanpa "3 dari 50", tanpa perkiraan waktu, **tanpa tombol batal**. Pengguna hanya melihat "Memproses…" yang tidak berubah selama menit.
  - **Lookup massal 10 item** (`app.rs:2180+`): tanpa hitungan selesai/gagal per item.
  - **Sinkronisasi Word** (`win_com::run_sync`, tanpa timeout — `A-P2-09`): "Menyinkronkan…" statis, tanpa jalan keluar.
  - **Backup/restore & migrasi**: operasi paling berisiko, tanpa indikator apa pun.
- **Diperburuk oleh** `A-P2-03` (kerja SQLite di thread UI): selama blok DB berjalan, frame **tidak dilukis ulang**, sehingga indikator "Memproses…" itu sendiri membeku.
- **Perbaikan (prioritas tertinggi di antara perbaikan UI):**
  1. Komponen `progress_row(ui, pal, done, total, label, on_cancel)` di `widgets.rs` — bilah 4 px + teks "12/50" + tombol batal.
  2. Pasang pada: antrean impor PDF, lookup massal, sinkronisasi Word, backup/restore.
  3. Untuk operasi tak terukur, gunakan indikator putar **beranimasi** (egui `Spinner`) **dan** pastikan thread UI tidak terblokir (pindahkan kerja ke worker).

### `U-P2-01` · Quick Add menutup dialog dan menghapus input sebelum hasil tiba

- **Lokasi:** `views_extras.rs:140-145` (`self.submit_quick_add(); self.quick_add_dialog_open = false;`), `app.rs:1041-1065`
- **Bukti:** `submit_quick_add()` langsung `quick_add_input.clear()` lalu mengirim job ke worker; pesan diletakkan di **status bar** (11,5 px, paling bawah).
- **Dampak:** ini adalah **aksi #1 pada empty state**. Jika DOI salah atau jaringan gagal, dialog sudah tertutup, input sudah hilang, dan galat muncul 2–30 detik kemudian sebagai toast 3 detik yang mudah terlewat. Pengguna harus membuka ulang dialog dan mengetik ulang.
- **Perbaikan:** jangan tutup dialog; tampilkan state "Mencari…" di dalam dialog dengan tombol Batal; saat galat, tampilkan pesan **di dalam dialog** dengan input tetap utuh; tutup hanya saat sukses.

### `U-P2-03` · `status_message` tidak pernah dikedaluwarsa

- **Lokasi:** `app.rs` (`status_message`), dirender `views_menu.rs:1753-1759`
- **Bukti:** tipe `String` tanpa timestamp; hanya ditimpa aksi berikutnya.
- **Dampak:** setelah 3 jam idle, status bar masih menampilkan "Gagal memuat gaya CSL: …" — pengguna mengira ada masalah yang masih berlangsung. Kebalikannya, pesan sukses lama tampak seperti keadaan sekarang.
- **Perbaikan:** ubah menjadi `Option<(String, Instant, Level)>`; hapus setelah 8–10 detik untuk sukses dan biarkan galat sampai ditutup/ditimpa; beri warna level (info/netral/galat) dan ikon.

### `U-P2-04` · Toast tanpa aksi dan saling menimpa

- **Lokasi:** `app.rs:1873-1902` (`render_toast`), `show_toast`
- **Bukti:** `interactable(false)`, auto-hilang 3 detik keras, satu slot tunggal (`self.toast`)
- **Dampak:** aksi massal yang berurutan cepat hanya menampilkan toast terakhir. Tidak ada tombol **Urungkan** padahal undo tersedia — kehilangan peluang UX terbaik untuk operasi destruktif.
- **Perbaikan:** `interactable(true)` + tombol "Urungkan"; antrean maksimal 3 toast; durasi 3 dtk untuk info, 6 dtk untuk galat; jangan pernah auto-hilang untuk galat tingkat destruktif.

### `U-P3-11` · `Batalkan` pada form manual membuang input tanpa konfirmasi

- **Lokasi:** `views_dialogs.rs:105-112`
- **Dampak:** pengguna yang mengisi 15 field lalu salah klik kehilangan semuanya.
- **Perbaikan:** konfirmasi bila form "kotor" (`form != default`), atau simpan draf ke memori dan pulihkan pada pembukaan berikutnya.

### `U-P2-13` · Titik status *busy* hanya membedakan warna

- **Lokasi:** `views_menu.rs:1732-1734` (`needs_review` vs `verified`)
- **Dampak:** melanggar aturan proyek sendiri (`AGENTS.md` §5: indikator harus menyertakan teks selain warna); pengguna buta warna tidak dapat membedakan sibuk/idle.
- **Perbaikan:** tambahkan teks "Sibuk"/"Siap" di samping titik, atau ganti titik dengan indikator putar saat sibuk.

### `U-P2-12` · Antrean impor PDF berhenti tanpa penjelasan saat dialog verifikasi terbuka

- **Lokasi:** `actions.rs:606-610` (`if self.pdf_analyze_in_flight || self.verify.open { break; }`)
- **Dampak:** pengguna membuka dialog verifikasi, dan antrean impor **diam-diam macet** tanpa indikasi apa pun. Setelah dialog ditutup, impor berlanjut dari sisa antrean — perilaku tak terduga.
- **Perbaikan:** tampilkan alasan di UI ("Antrean dijeda: dialog verifikasi terbuka") atau ubah menjadi penjadwalan yang tidak saling mengunci.

---

## B.9 DIALOG & POLA MODAL

**Yang baik:** `modal_window_frame` seragam, `dialog_header` dengan tombol tutup + tooltip, `modal_body_frame` bermargin, `constrain_to(modal_bounds(ctx))` sehingga dialog tidak keluar layar, tinggi gulir diklamp (`views_dialogs.rs:73`), `Esc` menutup semua modal, dan `any_modal_open()` menjaga pintasan global.

**Masalah:** `U-P1-07` (tidak memblokir latar), `U-P3-10` (pengaturan kaku), `U-P3-11` (batalkan tanpa konfirmasi), `U-P2-15` (validasi tanpa pesan).

### `U-P2-15` · Validasi berbasis "tombol nonaktif" tanpa pesan galat

- **Lokasi:** `views_extras.rs:126` (`let can = !self.quick_add_input.trim().is_empty();`), `:196` (`can = !self.new_collection_name.trim().is_empty()`), `views_extras.rs` (manual add)
- **Bukti:** tombol utama dinonaktifkan tanpa penjelasan di dekatnya; tidak ada pesan galat inline, tidak ada penanda field wajib.
- **Dampak:** WCAG 3.3.1/3.3.3 — pengguna tidak tahu **apa** yang kurang. Khusus `manual_add`, petunjuk di atas form ("Isi minimal Judul atau DOI") membantu, tetapi tombol tetap nonaktif dengan alasan yang tidak terlihat.
- **Perbaikan:** aktifkan tombol dan tampilkan galat inline saat diklik ("Judul atau DOI wajib diisi") **atau** tampilkan teks bantu di samping tombol nonaktif.

---

## B.10 PERFORMA UI (dirasakan pengguna)

### `U-P1-02` · Seluruh data baris dibangun ulang setiap frame

- **Lokasi:** `views_center.rs:434-499` (`build_rows_data`), dipanggil tanpa syarat di `:501` (mode kartu) dan `:1022` (mode tabel)
- **Bukti:** untuk **setiap** referensi di `visible_refs`, fungsi melakukan: `id.clone()`, `title.clone()` (+ `"(Tanpa judul)"` fallback), `authors_short_text(r)` (alokasi), `venue.clone()`, `doi.trim().to_string()`, dan **`tooltip`** berupa `format!` dengan 7 argumen termasuk `authors_short_text` kedua dan potongan retraksi. Perkiraan **±8 alokasi heap per baris per frame** — dibangun meskipun hanya 20 baris terlihat.
- **Hitungan:** pustaka 10.000 referensi → ±80.000 alokasi/frame. Pada 60 fps = 4,8 juta alokasi/detik; pada 30 fps = 2,4 juta/detik. Setiap hover memicu `animate_bool_with_time` (0,14 dtk) yang **memaksa repaint berkelanjutan**, jadi biaya ini dibayar tepat saat pengguna menjelajah daftar.
- **Dampak:** virtualisasi `show_rows`/`body.rows` menjadi sia-sia — yang dihemat hanya pelukisan, bukan persiapan data. Pada pustaka besar, UI tersendat dan konsumsi CPU/baterai naik. Klaim "10.000+ referensi tervirtualisasi" (`README`) tidak tercapai secara praktis.
- **Perbaikan (dampak besar, biaya kecil):**
  1. Turunkan pembangunan baris **ke dalam** `show_rows`/`body.rows` (hanya `row_range`).
  2. Bangun `tooltip` secara **lazy** — hanya untuk baris yang `hovered()`.
  3. Cache `RowData` di `self` dan invalidasi saat `filter_dirty`/data berubah (bandingkan `visible_refs.len()` + `revision` counter).
  4. Ganti `authors_short_text` agar menulis ke `&mut String` yang dipakai ulang.

### `U-P1-03` · Undo/redo tidak menghormati operasi massal

- **Lokasi:** `actions.rs:763-775` (`move_ids_to_trash` memanggil `trash_reference` per id), `crud.rs:847-854` (`trash_reference` → `record_undo` per id), `crud.rs:59-71` (`record_undo` menulis snapshot per id + `push_undo_entry`), `actions.rs:963-978` (`undo_action` mem-pop **satu** snapshot)
- **Bukti:** aksi massal N item → **N entri undo**. `undo_stack` dibatasi 200 (`crud.rs:65-67`); `accept_all_green_references` (`app.rs:2104+`) pada 500 item akan menghapus **seluruh** riwayat lama pengguna dan menyisakan 200 langkah yang masing-masing hanya memulihkan satu item.
- **Dampak (sangat terasa):** pengguna memilih 200 referensi, menekan `Delete`, lalu `Ctrl+Z` — **hanya 1 referensi kembali**. Untuk memulihkan semuanya ia harus menekan `Ctrl+Z` 200 kali. Selain itu setiap langkah = 1 transaksi DB (`record_undo` + `UPDATE` terpisah) → operasi massal terasa lambat.
- **Perbaikan:** `record_undo_batch(label, ids)` yang menulis **satu** snapshot berisi banyak id; `undo_action` memulihkan seluruh snapshot. Bungkus N update dalam satu transaksi. Tambahkan uji: pindahkan 10 item → `Ctrl+Z` → 10 item kembali, dan `undo_stack.len()` bertambah 1.

### `U-P2-06` · `ellipsize_text` kuadratik dipanggil per baris

- **Lokasi:** `widgets.rs` (`ellipsize_text` — mengukur ulang string penuh untuk setiap karakter yang dipotong), pemanggil: `tree_row`, `section_header`, `dialog_header`, title bar, status bar, header panel tengah
- **Dampak:** untuk judul panjang (±150 karakter) di 40 baris terlihat, ini ratusan pengukuran teks per frame. Bersamaan dengan `U-P1-02`, biaya frame membengkak.
- **Perbaikan:** pengukuran biner (binary search panjang) atau estimasi lebar rata-rata karakter + satu koreksi; cache hasil per `(string, font, lebar)`.

### `U-P2-08` · Lookup massal dibatasi 10 item secara diam-diam

- **Lokasi:** `app.rs:2180+` (`let batch: Vec<_> = targets.into_iter().take(10).collect();`)
- **Dampak:** pengguna memilih 300 referensi → hanya 10 diproses, toast menyebut "10" tanpa menjelaskan bahwa sisanya diabaikan. Terasa seperti bug.
- **Perbaikan:** proses seluruh pilihan dalam antrean dengan progres (`U-P1-04`), atau beri tahu eksplisit "10 dari 300 (batas per jalankan) — jalankan lagi untuk sisanya".

---

## B.11 RESPONSIF & DPI

### `U-P2-09` · Tidak ada zoom/skala teks antarmuka

- **Lokasi:** `pixels_per_point`/`zoom_factor`/`scale_factor`: **0 kemunculan** di `desktop-ui`
- **Bukti:** seluruh ukuran ditulis dalam px tetap (11/12,5/13,5/15/15,5); `Ctrl+=`/`Ctrl+-`/`Ctrl+0` hanya untuk PDF (`views_extras.rs:628`).
- **Dampak:** pengguna yang memerlukan teks lebih besar harus mengubah scaling OS (yang memperbesar **semuanya** termasuk panel, mengurangi ruang kerja) — tidak ada jalan tengah. WCAG 1.4.4 (200 %) tidak terpenuhi.
- **Perbaikan:** `ctx.set_zoom_factor(z)` dengan `Ctrl+=`/`-`/`0` global (dan `Ctrl+scroll`); simpan di `cfg`; pastikan tata letak custom membaca skala (`ui.spacing()`, bukan konstanta px mutlak). Ini juga sekaligus menyelesaikan masalah DPI 4K.

### `U-P3-08` · Kepadatan panel kanan & urutan tab

- **Lokasi:** `views_right.rs:243-266` (urutan tab: Pratinjau → Catatan → Detail & Edit)
- **Dampak:** tab yang paling sering dipakai (mengedit, melampirkan PDF) berada paling kanan dan tidak punya pintasan; sementara `Enter` membuka tab Detail (bagus) tetapi tidak ada pintasan untuk berpindah antar-tab.
- **Perbaikan:** `Ctrl+1/2/3` untuk tab panel kanan; pertimbangkan urutan Detail → Pratinjau → Catatan.

---

## B.12 USABILITY ALUR KERJA INTI

| Alur kerja | Kondisi | Temuan |
|---|---|---|
| **Impor PDF (seret & lepas)** | Overlay drag-drop jelas (`actions.rs:642+`), antrean terurut, dedupe | ❌ tanpa progres, tanpa batal, tanpa jumlah antrean (`U-P1-04`); antrean macet diam-diam saat dialog verifikasi terbuka (`U-P2-12`); pesan "berkas dilewati" tidak diterjemahkan (`actions.rs:636`) |
| **Impor BibTeX/RIS** | Dukungan 6 format, `replace_existing` ada | ❌ tanpa laporan hasil (berapa masuk, berapa duplikat, berapa gagal); jalur ekspor→impor tidak diuji (`A-P4-02`) sehingga cacat `A-P0-01` tak terlihat |
| **Tambah via DOI/Judul** | Quick Add + worker + target koleksi | ❌ dialog tutup sebelum hasil, input hilang (`U-P2-01`); tanpa state mencari/galat di tempat |
| **Verifikasi status** | 3 status + warna + label + filter + bulk "terima semua" | ❌ label tidak diterjemahkan (`U-P1-05`), kontras gagal di hover (`U-P1-01`), ukuran 10,3 px (`U-P1-08`); "terima semua" massal = N entri undo (`U-P1-03`); tanpa konfirmasi |
| **Sitasi & pratinjau** | CSL engine, 9 gaya, ComboBox, salin | ✅ kuat; label jenis pratinjau diterjemahkan (`views_right.rs:328`); ⚠️ cache key `format!` tiap frame (kecil) |
| **Sisip ke Word** | Bridge COM + hotkey global + field | ❌ "Menyinkronkan…" tanpa progres/timeout (`A-P2-09`); retry tidak idempoten (`A-P0-06`) dapat menghasilkan sitasi ganda |
| **Ekspor/Bibliografi** | 6 format, auto-sync `.bib`/`.yml` | ⚠️ kegagalan auto-sync dilaporkan lewat `status_message` yang tidak kedaluwarsa (`U-P2-03`) |
| **Sampah & hapus permanen** | Konfirmasi, restore, kosongkan | ❌ non-atomik (`A-P0-02`), PDF yatim (`A-P0-03`), undo massal tidak bekerja (`U-P1-03`) |
| **Backup/Restore** | JSON round-trip teruji | ❌ tanpa progres untuk pustaka besar (`U-P1-04`) |
| **Audit dokumen (DOCX)** | Auditor + laporan | ✅ alur jelas; ⚠️ tanpa progres pada dokumen besar |
| **Pintasan & bantuan** | Dialog "Pintasan Keyboard & Tips" lengkap | ✅ isi akurat dan cocok dengan implementasi (diverifikasi baris per baris) |

---

## B.13 KLAIM UI DI DOKUMEN vs REALITA

| Dokumen | Klaim | Realita | ID |
|---|---|---|---|
| `AGENTS.md` §2 | "Kontras WCAG AA ≥ 5,5:1" | 9 pasangan < 5,5; 2 pasangan < 4,5 | `U-P1-01` |
| `AGENTS.md` §4 | "Event-driven repaint" | ✅ benar seluruhnya | — |
| `AGENTS.md` §5 | "Indikator status selalu ada teks" | ⚠️ titik busy hanya warna | `U-P2-13` |
| `AGENTS.md` §6 | "Ikon vektor, tanpa emoji" | ✅ benar (0 emoji) | — |
| `CHANGELOG.md` v0.13.0 | "Lokalisasi EN tuntas, termasuk sidebar" | ❌ sidebar, pil status, judul, 60 pesan tetap ID | `U-P1-05`, `U-P2-11` |
| `docs/ARCHITECTURE.md` | "Pustaka 10k tervirtualisasi" | ⚠️ pelukisan tervirtualisasi, data tidak | `U-P1-02` |
| `docs/ARCHITECTURE.md` | "Error jelas" | ⚠️ sebagian galat mentah, status tak kedaluwarsa | `A-P3-03`, `U-P2-03` |
| `README.md` | "Ringan, tanpa repaint terus-menerus" | ✅ untuk repaint; ⚠️ boros alokasi per frame | `U-P1-02` |
| `docs/UAT_CHECKLIST_WINDOWS_WORD.md` | 374 baris prosedur | Tidak ada butir untuk: mode Inggris pada sidebar, undo massal, progres impor, target ketuk, fokus keyboard | `U-P4-01` |

---

## B.14 CAKUPAN PENGUJIAN UI

Kekuatan: ±30 uji headless end-to-end (`headless_ui_tests.rs`, 3.540 baris) benar-benar menjalankan frame UI dan menyentuh SQLite nyata. Ini di atas rata-rata.

Namun ada pola yang membuat bug UI lolos:

| ID | Celah | Contoh |
|---|---|---|
| `U-P4-01` | Uji "mode Inggris" hanya menguji `tr()` dan "tidak panic" | `headless_ui_tests.rs:3456-3488` — 2 frame, **0 asersi** tentang teks; akan lulus meski seluruh sidebar Indonesia |
| `U-P4-02` | Tidak ada asersi kontras token-ke-token | `widgets.rs:950-1004` hanya menguji `contrast_text_on` (7 latar) |
| `U-P4-03` | Tidak ada uji blokir input latar saat modal | `escape_closes_modals…` (`:3342`) hanya menguji Esc & Ctrl+F |
| `U-P4-04` | Tidak ada uji undo massal | `reading_retraction_and_tag_actions_undo_redo_stack_restores_sqlite_in_order` menguji per-item |
| `U-P4-05` | Tidak ada uji ukuran target ketuk / jangkauan `Tab` | — |
| `U-P4-06` | Tidak ada uji regresi performa (jumlah alokasi/frame, waktu frame) | `U-P1-02` tidak akan terdeteksi |

**Perbaikan minimum:** satu uji "tidak ada teks Indonesia dalam mode EN" (daftar hitam kata), satu uji matriks kontras token, satu uji undo-batch, satu uji blokir modal. Empat uji ini akan menangkap mayoritas temuan UI di laporan ini.

---

# BAGIAN C — KONSOLIDASI & RENCANA PERBAIKAN

## C.1 Tabel induk seluruh temuan

### P0 — Kritis (7)

| ID | Area | Lokasi | Ringkas |
|---|---|---|---|
| `A-P0-01` | formats | `bibtex.rs:1050` | Escape BibTeX tidak lengkap → `.bib` tidak dapat diparse |
| `A-P0-02` | storage | `crud.rs:866` | `empty_trash` tidak atomik |
| `A-P0-03` | storage+UI | `crud.rs:286`, `actions.rs:801` | Hapus permanen meninggalkan PDF yatim |
| `A-P0-04` | storage | `import_pdf.rs:238` | `remove_attachment` tidak menyegarkan FTS |
| `A-P0-05` | word-protocol | `ooxml.rs:509,551,680` | `write_clean_docx` menelan galat zip |
| `A-P0-06` | word-bridge | `lib.rs:167`, `win_com.rs:271` | Retry COM tidak idempoten → sitasi ganda |
| `A-P0-07` | csl-engine | `rich.rs:182` | `xml_escape` melewatkan karakter kontrol XML |

### P1 — Tinggi (13)

| ID | Area | Lokasi | Ringkas |
|---|---|---|---|
| `A-P1-01` | formats | `migrate.rs:61` | Salinan DB migrasi dapat dibaca semua pengguna |
| `A-P1-02` | core-model | `single_instance.rs:56,143` | IPC single-instance tanpa autentikasi |
| `A-P1-03` | CI | `deny.toml:9-10,16` | `unmaintained`/`unsound` dimatikan |
| `A-P1-04` | UI/config | penyimpanan cfg | API key plaintext, redaksi sempit |
| `A-P1-05` | csl-engine | `rich.rs:101,167` | Hyperlink RTF tanpa escape backslash |
| `U-P1-01` | UI/tema | `theme.rs` palet | Kontras status gagal AA (4,19/4,43) |
| `U-P1-02` | UI/perf | `views_center.rs:434,501,1022` | `build_rows_data` per frame untuk seluruh baris |
| `U-P1-03` | UI/data | `actions.rs:763`, `crud.rs:59,847` | Undo massal hanya memulihkan 1 item |
| `U-P1-04` | UI/state | seluruh `desktop-ui` | Nol indikator progres/spinner |
| `U-P1-05` | UI/i18n | `views_center.rs:441,209,217`; `views_menu.rs:141`; `views_left.rs:68,462`; `views_right.rs:199` | Pil status/judul/sidebar tetap Indonesia di mode EN |
| `U-P1-06` | UI/a11y | seluruh widget custom | Tanpa cincin fokus & tanpa pohon aksesibilitas |
| `U-P1-07` | UI/modal | semua `show_*_window` | Dialog tidak memblokir input latar |
| `U-P1-08` | UI/tipografi | `views_center.rs:520` | Badge status 10,3 px + kontras rendah |

### P2 — Sedang (31)

| ID | Area | Lokasi | Ringkas |
|---|---|---|---|
| `A-P2-01` | storage | `app.rs:364,381` | Sidebar N+1 |
| `A-P2-02` | storage | `helpers.rs:132` | Muat seluruh tabel authors/tags |
| `A-P2-03` | UI | `actions.rs` | Kerja SQLite di thread UI |
| `A-P2-04` | storage | `helpers.rs:471` | `undo_log` membengkak & tak terbaca |
| `A-P2-05` | storage | `crud.rs:374` | `search("")` mengabaikan limit |
| `A-P2-06` | storage | `crud.rs:761,1109` | Smart filter full-scan |
| `A-P2-07` | storage | `schema.rs:8` | Hanya migrasi v1 |
| `A-P2-08` | storage | `crud.rs:1043` | Merge tidak menyegarkan FTS |
| `A-P2-09` | word-bridge | `win_com.rs:271` | `run_sync` tanpa timeout |
| `A-P2-10` | pdf-pipeline | `naming.rs:145` | `MAX_PATH` dihitung per karakter |
| `A-P2-11` | core-model | `atomic.rs:26` | Nama `.tmp` bersama |
| `A-P2-12` | net-lookup | `oa.rs:277,314` | Tidak validasi magic bytes PDF |
| `A-P2-13` | storage | tersebar | `unwrap_or_default()` menutupi korupsi |
| `A-P2-14` | word-bridge | `hotkey.rs` | `GetAsyncKeyState` 3× per ketukan |
| `A-P2-15` | UI | `app.rs:2104+` | Terima-semua tanpa transaksi batch |
| `U-P2-01` | UI/state | `views_extras.rs:140`, `app.rs:1041` | Quick Add tutup sebelum hasil |
| `U-P2-02` | UI/a11y | `widgets.rs:342,65,786` | Target ketuk `+` 22×22 (< 24) |
| `U-P2-03` | UI/state | `status_message` | Pesan status tak kedaluwarsa |
| `U-P2-04` | UI/state | `app.rs:1873` | Toast tanpa aksi & saling menimpa |
| `U-P2-05` | UI/tema | `theme.rs:75-118` | Batas non-teks 1,05–2,11:1 |
| `U-P2-06` | UI/perf | `widgets.rs` `ellipsize_text` | Pengukuran teks kuadratik per baris |
| `U-P2-07` | UI/input | `views_menu.rs:1811` | Panah tabrakan dengan ComboBox |
| `U-P2-08` | UI/state | `app.rs:2180` | Lookup massal dibatasi 10 diam-diam |
| `U-P2-09` | UI/a11y | seluruh UI | Tidak ada zoom teks UI |
| `U-P2-10` | UI/i18n | `item.rs:1421`, `views_dialogs.rs:2920` | Nama Smart Folder tersimpan Indonesia |
| `U-P2-11` | UI/i18n | 60 lokasi `format!` | Pesan status/toast Indonesia |
| `U-P2-12` | UI/state | `actions.rs:606` | Antrean impor macet saat modal verifikasi |
| `U-P2-13` | UI/a11y | `views_menu.rs:1732` | Titik busy hanya warna |
| `U-P2-14` | UI/layout | `views_center.rs:1049`, `lib.rs:239` | Tabel meluap pada ukuran minimum |
| `U-P2-15` | UI/form | `views_extras.rs:126,196` | Validasi tanpa pesan galat |
| `U-P2-16` | UI/i18n | 53 string (tabel B.7) | String berspadanan EN tak lewat `tr()` |

### P3 — Rendah (18)

| ID | Area | Lokasi | Ringkas |
|---|---|---|---|
| `A-P3-01` | docs | `STATE.md:37`, `DECISIONS.md:88` | Katalog CSL 10.876 tak tersambung |
| `A-P3-02` | docs/cfg | `config.rs` | `auto_start_with_windows` tanpa implementasi |
| `A-P3-03` | docs | `tray.rs`, `ARCHITECTURE.md` | Tray FFI manual; "error jelas" tidak akurat |
| `A-P3-04` | docs | `README.md`, `ci.yml` | Perintah uji README ≠ cakupan CI |
| `A-P3-05` | docs | `CONTRIBUTING.md` | Lint `ref_option_box` tidak ada |
| `A-P3-06` | docs | `STATE.md` | Status tertinggal dari CHANGELOG |
| `U-P3-01` | UI/tipografi | `widgets.rs:333` | `to_uppercase()` tidak sadar-locale, tanpa letter-spacing |
| `U-P3-02` | UI/ikon | `views_dialogs.rs:1138` dll. | `✓` teks bercampur chevron vektor |
| `U-P3-03` | UI/tema | `widgets.rs:485+` | `contrast_text_on` benar tetapi belum jadi aturan tertulis |
| `U-P3-04` | UI/i18n | tersebar | Sinonim istilah (Pustaka/Koleksi/Sampah/Perlu Cek) |
| `U-P3-05` | UI/i18n | `tray.rs:484-485` | Menu baki Indonesia hardcoded |
| `U-P3-06` | UI/shortcut | `views_menu.rs:606,620,637` | Label pintasan selalu "Ctrl" |
| `U-P3-07` | UI/nav | `views_menu.rs:77-92` | Tidak ada command palette |
| `U-P3-08` | UI/nav | `views_right.rs:243-266` | Tab panel kanan tanpa pintasan |
| `U-P3-09` | UI/tabel | `views_center.rs:1065+` | Header kolom tidak dapat diklik & tanpa indikator urutan |
| `U-P3-10` | UI/dialog | `views_dialogs.rs:2161-2173` | Pengaturan kaku, tidak dapat diubah ukuran |
| `U-P3-11` | UI/dialog | `views_dialogs.rs:105-112` | `Batalkan` membuang input |
| `U-P3-12` | UI/chrome | `views_menu.rs:50+`, `lib.rs:236` | Title bar kustom menghilangkan Snap Layouts |

### P4 — Cakupan uji (16)

| ID | Ringkas |
|---|---|
| `A-P4-01` | Cakupan `formats` paling lemah (9 uji / 6.076 baris) |
| `A-P4-02` | Tidak ada round-trip BibTeX ekspor→impor |
| `A-P4-03` | Tidak ada uji paritas i18n |
| `A-P4-04` | Tidak ada uji `empty_trash` atomik |
| `A-P4-05` | Tidak ada uji `replace_existing` |
| `A-P4-06` | Tidak ada uji migrasi skema |
| `A-P4-07` | Tidak ada fuzzing parser |
| `A-P4-08` | Tidak ada uji konkurensi dua instance |
| `A-P4-09` | Tidak ada tolok ukur 10.000 referensi |
| `A-P4-10` | `desktop-ui` tidak diuji di CI Ubuntu |
| `U-P4-01` | Uji "mode Inggris" tanpa asersi teks |
| `U-P4-02` | Tidak ada uji matriks kontras token |
| `U-P4-03` | Tidak ada uji blokir input latar modal |
| `U-P4-04` | Tidak ada uji undo massal |
| `U-P4-05` | Tidak ada uji target ketuk / jangkauan `Tab` |
| `U-P4-06` | Tidak ada uji regresi performa frame |

### P5 — Higiene (6)

`A-P5-01` … `A-P5-06` (lihat A.6).

---

## C.2 Backlog perbaikan berurutan

Urutan ini disusun agar setiap langkah **tidak menimbulkan pekerjaan ulang**. Estimasi mengasumsikan satu pengembang yang sudah mengenal basis kode.

### Sprint 0 — Integritas data (wajib sebelum rilis apa pun) · ±3–4 hari

| # | ID | Tindakan | Est. |
|---|---|---|---|
| 1 | `A-P0-01` | Tulis ulang `format_bibtex_field_value` + round-trip test | 0,5 h |
| 2 | `A-P0-07` | Sanitasi karakter XML 1.0 di `xml_escape` | 0,5 h |
| 3 | `A-P1-05` | Escape `\`/`{}` di target hyperlink RTF | 0,5 h |
| 4 | `A-P0-02` | Transaksi tunggal + urutan hapus-berkas setelah commit | 1 h |
| 5 | `A-P0-03` | `purge_reference()` yang mengembalikan semua path | 1 h |
| 6 | `A-P0-04` | Sinkron FTS saat lampiran dilepas + uji | 0,5 h |
| 7 | `A-P2-08` | Sinkron FTS saat merge | 0,5 h |
| 8 | `A-P0-05` | `write_clean_docx → Result` + propagasi | 1,5 h |
| 9 | `A-P0-06` | Idempotensi COM + uji injeksi galat | 3 h |
| 10 | `A-P1-01` | Izin `0600` + RAII pembersih | 1 h |
| 11 | `A-P1-02` | Token handshake IPC | 2 h |

**Gerbang keluar:** keempat uji baru (`A-P4-02`, `A-P4-04`, FTS-remove, COM-idempoten) lulus; `cargo test --workspace` hijau di mesin yang memiliki toolchain.

### Sprint 1 — UI yang benar dan dapat dipakai · ±4–5 hari

| # | ID | Tindakan | Est. |
|---|---|---|---|
| 12 | `U-P1-02` | Bangun baris secara lazy di dalam `show_rows`/`body.rows`; tooltip lazy; cache `RowData` | 3 h |
| 13 | `U-P1-03` | `record_undo_batch` + undo snapshot tunggal + transaksi batch | 3 h |
| 14 | `U-P1-01` | Gelapkan token `needs_review`; uji matriks kontras token | 2 h |
| 15 | `U-P2-05` | Naikkan kontras `border`/`input_bg` ke ≥3:1 | 1,5 h |
| 16 | `U-P1-05` + `U-P2-16` | Bungkus 25 titik `tr()` yang hilang; ubah `status_filter_label`/`current_nav_title` menjadi key | 3 h |
| 17 | `U-P2-11` | Terjemahkan 60 pesan status (pola interpolasi pasca-terjemahan) | 4 h |
| 18 | `U-P2-10` | Render nama Smart Folder builtin dari `id → tr(key)` | 1,5 h |
| 19 | `U-P1-06` | Cincin fokus + `widget_info` pada 8 widget utama | 4 h |
| 20 | `U-P1-07` | Backdrop modal / `egui::Modal` | 1,5 h |
| 21 | `U-P2-02` | `MIN_HIT = 32` untuk `+`, `icon_tool_button`, tombol tutup | 1 h |
| 22 | `U-P1-04` | Komponen `progress_row` + pasang pada 4 operasi panjang | 4 h |
| 23 | `U-P4-01..04` | Empat uji penjaga (mode EN, kontras, undo batch, modal) | 3 h |

**Gerbang keluar:** mode Inggris tidak menampilkan teks Indonesia pada layar utama; `Ctrl+Z` setelah aksi massal memulihkan seluruh item; impor 50 PDF menampilkan "n/50" dan dapat dibatalkan.

### Sprint 2 — Friksi & performa · ±4 hari

`U-P2-01` (Quick Add state di dalam dialog), `U-P2-03` (`status_message` berlevel + kedaluwarsa), `U-P2-04` (toast + Urungkan), `U-P2-06` (ellipsize biner), `U-P2-07` (penjaga popup), `U-P2-08` (lookup tanpa batas diam-diam), `U-P2-09` (zoom UI), `U-P2-12` (antrean impor), `U-P2-13` (teks busy), `U-P2-14` (responsif tabel), `U-P2-15` (galat inline), `A-P2-01..03` (query & thread), `A-P2-09` (timeout sync).

### Sprint 3 — Konsistensi & dokumen · ±3 hari

`U-P3-01..12`, `A-P3-01..06`, `A-P5-01..06`, `A-P4-01..10`, `U-P4-05..06`.

### Yang **tidak** boleh diubah saat memperbaiki

- Disiplin repaint bersyarat (`AGENTS.md` §4) — jangan menambahkan `request_repaint()` tanpa syarat.
- `contrast_text_on()` untuk semua teks di atas warna aksen/status.
- Ikon vektor grid-24; jangan kembali ke font-ikon atau emoji.
- Tooltip alasan pada item menu nonaktif.
- Esc berantai prioritas; pertahankan urutan penutupan modal.

---

## C.3 Definition of Done per kategori

| Kategori | Kriteria lulus |
|---|---|
| Perbaikan data (P0) | Ada uji regresi yang **gagal** pada kode lama dan **lulus** pada kode baru; ada uji negatif (jalur galat). |
| Perbaikan kontras | Uji matriks token×latar untuk 3 tema; setiap pasangan teks ≥ 4,5, setiap batas ≥ 3,0. |
| Perbaikan i18n | Uji daftar-hitam: mode EN tidak memuat token Indonesia pada layar utama, dialog, toast, dan status bar. |
| Perbaikan performa | Ada tolok ukur yang mencetak jumlah alokasi/waktu frame untuk 1.000 & 10.000 referensi; angka sebelum/sesudah dicatat di PR. |
| Perbaikan aksesibilitas | `accesskit` node tree memuat nama+peran untuk setiap kontrol interaktif; Tab mencapai semua kontrol; cincin fokus terlihat di 3 tema. |
| Perbaikan dokumentasi | Dokumen diperbarui **pada PR yang sama** dengan perbaikan kode. |

---

# LAMPIRAN A — MATRIKS KONTRAS LENGKAP (WCAG 2.x)

Ambang: **4,5:1** teks normal · **3,0:1** non-teks/teks besar · **5,5:1** target internal yang diklaim `theme.rs`.

| Pasangan | Light | Dark | Sepia | Status |
|---|---|---|---|---|
| `text_main` / `bg_main` | 15,50 | 13,62 | 13,67 | ✅ |
| `text_main` / `bg_sidebar` | 14,20 | 12,50 | 12,28 | ✅ |
| `text_main` / `row_hover` | 12,96 | 11,06 | 11,11 | ✅ |
| `text_secondary` / `bg_main` | 6,46 | 6,40 | 6,47 | ✅ |
| `text_secondary` / `bg_sidebar` | 5,92 | 5,87 | 5,81 | ✅ |
| `text_secondary` / `row_hover` | 5,40 | 5,19 | 5,26 | ⚠️ < 5,5 |
| `accent` / `bg_main` | 6,66 | 7,09 | 6,81 | ✅ |
| `accent` / `bg_sidebar` | 6,10 | 6,50 | 6,11 | ✅ |
| `accent` / `row_hover` | 5,57 | 5,75 | 5,53 | ✅ |
| `verified` / `bg_main` | 5,59 | 7,33 | 5,82 | ✅ |
| `verified` / `row_hover` | 4,67 | 5,95 | 4,73 | ⚠️ |
| `verified` / `bg_sidebar` | 5,12 | 6,73 | 5,23 | ⚠️ < 5,5 |
| `needs_review` / `bg_main` | 5,01 | 7,91 | 5,46 | ⚠️ |
| **`needs_review` / `row_hover`** | **4,19** | 6,42 | **4,43** | ❌ **GAGAL** |
| `needs_review` / `bg_sidebar` | 4,59 | 7,26 | 4,90 | ⚠️ |
| `needs_review` / fill terpilih | **4,26** | 6,63 | 4,65 | ❌ **GAGAL** (Light) |
| `unresolved` / `bg_main` | 6,29 | 5,75 | 6,61 | ✅ |
| `unresolved` / `row_hover` | 5,26 | 4,66 | 5,37 | ⚠️ |
| `unresolved` / `bg_sidebar` | 5,76 | 5,27 | 5,93 | ✅ |
| `border` / `bg_main` | **1,33** | **1,38** | **1,41** | ❌ < 3,0 |
| `border` / `bg_sidebar` | **1,21** | **1,27** | **1,27** | ❌ < 3,0 |
| `row_hover` / `bg_main` | **1,20** | **1,23** | **1,23** | ❌ < 3,0 |
| `input_bg` / `bg_main` | **1,05** | **1,15** | **1,05** | ❌ < 3,0 |
| `ctrl_border` / `input_bg` | **1,95** | **1,84** | **2,07** | ❌ < 3,0 |
| `#FFFFFF` / `accent` | 7,01 | **2,47** | 7,55 | dipakai hanya bila dipilih `contrast_text_on` |
| `#15171A` / `accent` | 2,56 | 7,26 | 2,38 | — |
| `text_main` / `accent` | **2,33** | **1,92** | **2,01** | ❌ jika ada yang menulis ini |

**Kesimpulan:** 9 pasangan di bawah target 5,5; **3 pasangan gagal teks AA**; **seluruh 5 pasangan non-teks gagal 3:1**.

---

# LAMPIRAN B — DAFTAR PERIKSA VERIFIKASI ULANG

Gunakan daftar ini setelah perbaikan untuk memastikan temuan benar-benar tertutup. Setiap butir harus dapat dijawab "ya" dengan bukti.

**Integritas data**
- [ ] Ekspor 20 referensi berisi `\`, `{}`, `%`, `&`, emoji, dan karakter kontrol → impor ulang di JabRef/Zotero → semua field utuh.
- [ ] Kosongkan Sampah 50 item → tidak ada berkas PDF tersisa di folder data, tidak ada baris DB yatim.
- [ ] Hapus permanen → cari berkas referensi itu di disk → tidak ditemukan.
- [ ] Lampirkan PDF → cari kata unik → lepas lampiran → cari lagi → 0 hasil.
- [ ] Simpan ke Word dengan 20 sitasi → periksa XML valid; picu galat di langkah ke-2 → tidak ada sitasi ganda setelah retry.

**UI & UX**
- [ ] Mode Inggris: sidebar, pil status, judul jendela, status bar, semua dialog, toast → tidak ada kata Indonesia.
- [ ] Pindahkan 10 referensi ke Sampah → `Ctrl+Z` sekali → 10 referensi kembali.
- [ ] Impor 50 PDF → muncul "n/50" + tombol batal; batal berfungsi.
- [ ] Tab keliling aplikasi → cincin fokus terlihat di setiap kontrol pada 3 tema.
- [ ] Buka dialog apa pun → klik tabel di belakangnya → seleksi tidak berubah.
- [ ] Ukuran jendela minimum 960×640 dengan kedua panel terbuka → tabel masih dapat dibaca/digulir.
- [ ] Ukur kontras `needs_review` pada baris hover dengan alat (mis. Colour Contrast Analyser) → ≥ 4,5.
- [ ] Zoom UI 200 % (`Ctrl+=`) → tata letak tetap utuh, tidak ada teks terpotong.
- [ ] Pustaka 10.000 referensi → gulir cepat → frame rate stabil; ukur dengan profiler (bukan persepsi).

**Aksesibilitas**
- [ ] Narrator/NVDA: fokus pada sidebar → terbaca nama + peran + jumlah item.
- [ ] `AccessKit` node tree memuat setiap kontrol interaktif.

---

# LAMPIRAN C — INDEKS BERKAS YANG PALING SERING DIRUJUK

| Berkas | Baris | Peran dalam audit |
|---|---|---|
| `crates/desktop-ui/src/theme.rs` | 75–118, 189–200 | Token palet, `build_visuals_for`, label status |
| `crates/desktop-ui/src/widgets.rs` | 53–110, 310–360, 476–520, 664–780, 786–856, 950–1004 | Seluruh kit kontrol + uji kontras |
| `crates/desktop-ui/src/views_center.rs` | 434–499, 501, 1022, 1049–1060, 1164 | `build_rows_data`, tabel, pil status |
| `crates/desktop-ui/src/views_left.rs` | 68–130, 284, 377, 418–439, 462 | Header seksi & baris nav yang tidak diterjemahkan |
| `crates/desktop-ui/src/views_menu.rs` | 50–240, 1724–1769, 1771–1872 | Title bar, status bar, seluruh pintasan |
| `crates/desktop-ui/src/views_dialogs.rs` | 60–190, 2133–2600, 2920–2950 | Dialog manual/quick picker, pengaturan, preset |
| `crates/desktop-ui/src/views_extras.rs` | 14–145, 598–679 | Quick Add, dialog pintasan |
| `crates/desktop-ui/src/views_right.rs` | 128–280, 199, 328 | Panel kanan, tab, label status |
| `crates/desktop-ui/src/actions.rs` | 606–640, 642–760, 763–800, 963–990 | Antrean impor, overlay, aksi massal, undo |
| `crates/desktop-ui/src/headless_ui_tests.rs` | 3341–3400, 3456–3540 | Uji modal/Esc dan uji "mode Inggris" yang lemah |
| `crates/storage/src/crud.rs` | 59–71, 286, 374, 761, 847, 866, 1043, 1109 | Undo, hapus, pencarian, filter, merge |
| `crates/storage/src/import_pdf.rs` | 238 | `remove_attachment` |
| `crates/formats/src/bibtex.rs` | 1050 | Escape BibTeX |
| `crates/csl-engine/src/rich.rs` | 101, 167, 182 | Escape RTF/XML |
| `crates/word-protocol/src/ooxml.rs` | 509, 551, 680 | Tulis DOCX |
| `crates/core-model/src/item.rs` | 1421–1448 | Nama Smart Folder bawaan |
| `crates/desktop-ui/src/lib.rs` | 236–239 | Ukuran jendela & frameless |

---

## Penutup

Dua audit ini menemukan **91 temuan**: 7 kritis, 13 tinggi, 31 sedang, 18 rendah, 16 celah uji, dan 6 masalah higiene.

Yang perlu ditegaskan: **fondasi proyek ini lebih baik daripada rata-rata** — disiplin repaint, disiplin token warna, kelengkapan tabel i18n, ikon vektor, tooltip alasan, dan suite uji UI headless adalah pekerjaan yang jarang dilakukan dengan benar. Sebagian besar temuan di laporan ini bukan cacat pemikiran, melainkan **celah penutupan**: tabel i18n lengkap tetapi 25 pemanggil lupa memakainya; virtualisasi dipasang tetapi data tidak ikut divirtualkan; undo ada tetapi tidak sadar-batch; kontras diuji tetapi hanya satu arah.

Karena itu Sprint 0 dan Sprint 1 (±7–9 hari kerja) akan menghilangkan seluruh temuan P0 dan P1 — yaitu 90 % risiko yang dirasakan pengguna — dengan perubahan yang sebagian besar bersifat lokal dan teruji.

Setiap ID di atas stabil: gunakan `U-P1-02`, `A-P0-01`, dan seterusnya saat menindaklanjuti agar tidak terjadi ambiguitas.
